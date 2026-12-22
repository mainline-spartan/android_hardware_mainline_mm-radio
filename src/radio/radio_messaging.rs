/*
 * mm-radio HAL (https://github.com/GloDroid/mm-radio)
 *
 * SPDX-License-Identifier: GPL-3.0-only
 * Copyright (C) 2023 The GloDroid Project
 */

use crate::{
    mm_zbus::{
        consts::{
            mm_cbm_state, mm_modem_state, mm_sms_pdu_type,
            mm_sms_state::{RECEIVED, RECEIVING},
        },
        mm_cbm_proxy::CbmProxy,
        mm_cell_broadcast_proxy::CellBroadcastProxy,
        mm_messaging_proxy::MessagingProxy,
        mm_modem_proxy::ModemProxy,
        mm_sms_proxy::SmsProxy,
    },
    utils::{
        error::Error,
        iradio::{
            declare_async_iradio, def, entry_check, not_implemented, okay, respond, shared,
            sharedmut,
        },
        pdu_helpers::address::{address_from_pdu, address_to_pdu},
        sms_deliver_encode::{cbm_pdu_encode, sms_deliver_encode, sms_status_report_encode},
        sms_submit_decode::sms_submit_decode,
    },
};
use android_hardware_radio::aidl::android::hardware::radio::{
    RadioError::RadioError, RadioIndicationType::RadioIndicationType,
};
use android_hardware_radio_messaging::aidl::android::hardware::radio::messaging::{
    CdmaBroadcastSmsConfigInfo::*, CdmaSmsAck::*, CdmaSmsMessage::*, CdmaSmsWriteArgs::*,
    GsmBroadcastSmsConfigInfo::*, GsmSmsMessage::*, IRadioMessaging::*,
    IRadioMessagingIndication::*, IRadioMessagingResponse::*, ImsSmsMessage::*, SendSmsResult::*,
    SmsAcknowledgeFailCause::*, SmsWriteArgs::*,
};

use crate::utils::binder_async::{block_on, spawn};
use tokio::{
    sync::{oneshot, Mutex, RwLock},
    time::timeout,
};
use binder::{BinderFeatures, Strong};
use futures::{select, FutureExt, StreamExt};
use log::{error, info, warn};
use std::{
    collections::{BTreeMap, HashMap},
    sync::Arc,
    time::{Duration, Instant},
};
use zbus::{
    export::async_trait::async_trait,
    zvariant::{OwnedObjectPath, Value},
};

#[derive(Clone, Copy)]
struct SmsTicket {
    serial: i32,
    expect_more: bool,
}

type MultipartKey = (String, u16, u8);

struct MultipartBuffer {
    // The framework queues all segments in SMSDispatcher.sendRawPdu.
    // Keep their request serials until ModemManager has actually sent the SMS.
    parts: BTreeMap<u8, (String, SmsTicket)>,
    delivery_report_request: bool,
    created: Instant,
    smsc: String,
}

impl MultipartBuffer {
    fn insert(&mut self, seq: u8, total: u8, text: String, req: SmsTicket,
              report: bool, smsc: &str) -> Result<bool, ()> {
        if seq == 0 || seq > total || self.parts.contains_key(&seq) || self.smsc != smsc {
            return Err(());
        }
        self.delivery_report_request |= report;
        self.parts.insert(seq, (text, req));
        Ok(self.parts.len() == total as usize)
    }

    fn finish(self) -> (String, Vec<SmsTicket>) {
        let mut body = String::new();
        let mut requests = Vec::new();
        for (text, ticket) in self.parts.into_values() {
            body.push_str(&text);
            requests.push(ticket);
        }
        (body, requests)
    }
}

fn answer_sms(resp: &Strong<dyn IRadioMessagingResponse>, tickets: &[SmsTicket],
              error: RadioError, reference: i32) {
    let result = SendSmsResult {
        messageRef: reference, ackPDU: String::new(),
        errorCode: if error == RadioError::NONE { 0 } else { -1 },
    };
    for req in tickets {
        let status = respond(req.serial, error);
        let ack = if req.expect_more {
            resp.sendSmsExpectMoreResponse(&status, &result)
        } else {
            resp.sendSmsResponse(&status, &result)
        };
        if ack.is_err() { warn!("SMS response callback disconnected"); }
    }
}

#[derive(Default)]
pub struct RadioMessagingShared {
    modem_bound: bool,
    response: Option<binder::Strong<dyn IRadioMessagingResponse>>,
    indication: Option<binder::Strong<dyn IRadioMessagingIndication>>,

    modem_proxy: Option<ModemProxy<'static>>,
    messaging_proxy: Option<MessagingProxy<'static>>,
    cb_proxy: Option<CellBroadcastProxy<'static>>,

    incoming_sms_list: Vec<OwnedObjectPath>,
    incoming_cbm_list: Vec<OwnedObjectPath>,
    incoming_sms_process_lock: Arc<Mutex<()>>,
    incoming_sms_confirmation: Option<oneshot::Sender<bool>>,
    sms_binding: u64,
    sms_callbacks: u64,

    outgoing_multipart: HashMap<MultipartKey, MultipartBuffer>,
    smsc_address: String,
    memory_available: bool,
    cb_config: Vec<GsmBroadcastSmsConfigInfo>,
    cb_activated: bool,
}

#[derive(Default)]
pub struct RadioMessaging {
    pub shared: Arc<RwLock<RadioMessagingShared>>,
}

fn hex_to_bytes(hex: &str) -> Result<Vec<u8>, Error> {
    if !hex.is_ascii() || hex.len() % 2 != 0 {
        return Err(Error::new("Odd-length hex string"));
    }
    let mut bytes = Vec::with_capacity(hex.len() / 2);
    for i in (0..hex.len()).step_by(2) {
        bytes.push(u8::from_str_radix(&hex[i..i + 2], 16)?);
    }
    Ok(bytes)
}

fn clean_smsc_number(raw: &str) -> String {
    let trimmed = raw.trim();
    if trimmed.is_empty() || trimmed == "00" {
        return String::new();
    }
    // Strip AT-style "\"+375...\",145" wrapper if Android passes it
    let first_part = trimmed.split(',').next().unwrap_or(trimmed).trim();
    let unquoted = first_part.trim_matches('"').trim();
    // If it looks like a hex SMSC PDU (even length >= 4, all hex, no '+'), decode it
    if !unquoted.starts_with('+')
        && unquoted.len() >= 4
        && unquoted.len() % 2 == 0
        && unquoted.chars().all(|c| c.is_ascii_hexdigit())
    {
        if let Ok((addr, used)) = address_from_pdu(unquoted, true) {
            if used == unquoted.len() && !addr.is_empty() {
                return addr;
            }
        }
    }
    unquoted.to_string()
}

fn build_smsc_prefix(smsc: &str) -> String {
    if !smsc.is_empty() {
        if let Ok(pdu) = address_to_pdu(smsc, true) {
            return pdu;
        }
    }
    "00".to_string()
}

impl RadioMessagingShared {
    pub(crate) fn bind(
        shared_in: &Arc<RwLock<RadioMessagingShared>>,
        modem_proxy: &ModemProxy<'static>,
    ) -> Result<(), Error> {
        let binding;
        /* Setup shared structure */
        {
            let mut shared = block_on(shared_in.write());
            shared.reset_delivery();
            binding = shared.sms_binding;
            shared.modem_proxy = Some(modem_proxy.clone());
            let conn = modem_proxy.inner().connection();
            let path = modem_proxy.inner().path().to_string();
            shared.messaging_proxy =
                Some(block_on(MessagingProxy::builder(conn).path(path.clone()).build())?);
            shared.cb_proxy =
                block_on(CellBroadcastProxy::builder(conn).path(path).build()).ok();
            shared.memory_available = true;
            shared.modem_bound = true;
        }

        /* Subscribe for modem enable events to query pending SMS & CBM */
        let shared_in_c = shared_in.clone();
        spawn(async move {
            let result: Result<(), Error> = async {
                let mproxy = {
                    let shared = shared_in_c.read().await;
                    shared.modem_proxy.as_ref().ok_or(Error::noneopt())?.clone()
                };
                let _state = mproxy.state().await; /* get state here to avoid getting initial state below */
                let mut st_prop = mproxy.receive_state_changed().await;
                loop {
                    select! {
                        e = st_prop.next().fuse() => {
                            let state = e.ok_or(Error::noneopt())?.get().await?;
                            if state == mm_modem_state::ENABLED || state == mm_modem_state::REGISTERED {
                                info!("Modem enabled, querying pending SMS");
                                let _ = Self::query_pending_sms(&shared_in_c).await;
                                let _ = Self::query_pending_cbm(&shared_in_c).await;
                            }
                        },
                        complete => break,
                    };
                }

                Ok(())
            }
            .await;
            result.unwrap_or_else(|e| e.log());
        });

        /* Subscribe for new received SMS events */
        let shared_in_c = shared_in.clone();
        spawn(async move {
            let result: Result<(), Error> = async {
                let mproxy = {
                    let shared = shared_in_c.read().await;
                    shared.messaging_proxy.as_ref().ok_or(Error::noneopt())?.clone()
                };
                let mut added_signal = mproxy.receive_added().await?;
                let _ = Self::query_pending_sms(&shared_in_c).await;
                loop {
                    select! {
                        added = added_signal.next().fuse() => {
                            let added = added.ok_or(Error::noneopt())?;
                            let received = added.args()?.received;
                            if received {
                                let path = added.args()?.path;
                                spawn(Self::handle_message_received(shared_in_c.clone(), path.into(), binding));
                            }
                        }
                        complete => break,
                    }
                }

                Ok(())
            }
            .await;
            result.unwrap_or_else(|e| e.log());
        });

        /* Subscribe for new Cell Broadcast messages */
        let shared_in_c = shared_in.clone();
        spawn(async move {
            let cb_proxy = {
                let shared = shared_in_c.read().await;
                shared.cb_proxy.clone()
            };
            let Some(cb_proxy) = cb_proxy else {
                return;
            };
            let Ok(mut added_signal) = cb_proxy.receive_added().await else {
                return;
            };
            loop {
                select! {
                    added = added_signal.next().fuse() => {
                        let Some(added) = added else { break; };
                        if let Ok(args) = added.args() {
                            spawn(Self::handle_cbm_received(shared_in_c.clone(), args.path.into()));
                        }
                    }
                    complete => break,
                }
            }
        });

        Ok(())
    }

    pub(crate) fn unbind(shared_in: &Arc<RwLock<RadioMessagingShared>>) -> Result<(), Error> {
        let mut shared = block_on(shared_in.write());
        shared.reset_delivery();
        shared.modem_bound = false;
        shared.modem_proxy = None;
        shared.messaging_proxy = None;
        shared.cb_proxy = None;
        Ok(())
    }

    async fn query_pending_sms(shared_in: &Arc<RwLock<RadioMessagingShared>>) -> Result<(), Error> {
        let (messaging, binding) = {
            let shared = shared_in.read().await;
            if !shared.modem_bound || shared.indication.is_none() || !shared.memory_available {
                return Ok(());
            }
            (shared.messaging_proxy.clone().ok_or(Error::noneopt())?, shared.sms_binding)
        };
        for path in messaging.list().await? {
            spawn(Self::handle_message_received(shared_in.clone(), path, binding));
        }
        Ok(())
    }

    async fn query_pending_cbm(shared_in: &Arc<RwLock<RadioMessagingShared>>) -> Result<(), Error> {
        let (cb_proxy, conn) = {
            let shared = shared_in.read().await;
            let Some(cb) = shared.cb_proxy.clone() else {
                return Ok(());
            };
            let conn = shared.modem_proxy.as_ref().ok_or(Error::noneopt())?.inner().connection().clone();
            (cb, conn)
        };
        let Ok(cbms) = cb_proxy.list().await else {
            return Ok(());
        };
        for path in cbms {
            if let Ok(cbm_proxy) = CbmProxy::builder(&conn).path(path.clone()).build().await {
                if let Ok(state) = cbm_proxy.state().await {
                    if state == mm_cbm_state::RECEIVED || state == mm_cbm_state::RECEIVING {
                        spawn(Self::handle_cbm_received(shared_in.clone(), path));
                    }
                }
            }
        }
        Ok(())
    }

    fn reset_delivery(&mut self) {
        self.sms_binding = self.sms_binding.wrapping_add(1);
        self.incoming_sms_confirmation = None;
        self.incoming_sms_list.clear();
        self.smsc_address.clear();
        self.cancel_multipart();
    }

    fn cancel_multipart(&mut self) {
        let pending = std::mem::take(&mut self.outgoing_multipart);
        if let Some(response) = self.response.clone() {
            if !pending.is_empty() {
                spawn(async move {
                    for buf in pending.into_values() {
                        answer_sms(&response, &buf.finish().1, RadioError::RADIO_NOT_AVAILABLE, 0);
                    }
                });
            }
        }
    }

    fn confirm_delivery(&mut self, success: bool) {
        // There is no message ID in either GSM acknowledgement callback.
        if let Some(tx) = self.incoming_sms_confirmation.take() {
            let _ = tx.send(success);
        }
    }

    async fn deliver_pdu_and_wait_ack(
        shared_in: &Arc<RwLock<RadioMessagingShared>>,
        binding: u64,
        pdu_bytes: &[u8],
        is_status_report: bool,
    ) -> Result<(), Error> {
        let (tx, mut rx) = oneshot::channel::<bool>();
        {
            let mut shared = shared_in.write().await;
            if !shared.modem_bound || shared.sms_binding != binding || !shared.memory_available {
                return Err(Error::new("SMS delivery unavailable"));
            }
            let ind = shared.indication.clone().ok_or(Error::noneopt())?;
            let sent = if is_status_report {
                ind.newSmsStatusReport(RadioIndicationType::UNSOLICITED, pdu_bytes)
            } else {
                ind.newSms(RadioIndicationType::UNSOLICITED, pdu_bytes)
            };
            // The indication is oneway. Its ACK takes the same lock.
            sent?;
            shared.incoming_sms_confirmation = Some(tx);
        }
        // A timeout is not an ACK. Keep this slot reserved until Android
        // replies or callbacks are replaced. Never assign a late ACK to
        // another message or resend a segment that could be in flight.
        let ack = match timeout(Duration::from_secs(30), &mut rx).await {
            Ok(answer) => answer,
            Err(_) => {
                warn!("Android SMS acknowledgement pending, retaining modem copy");
                rx.await
            }
        };
        match ack {
            Ok(true) => Ok(()),
            Ok(false) => Err(Error::new("Android rejected incoming SMS")),
            Err(_) => Err(Error::new("SMS callback disconnected")),
        }
    }

    async fn handle_message_received(
        shared_in: Arc<RwLock<RadioMessagingShared>>,
        path: OwnedObjectPath,
        binding: u64,
    ) -> Result<(), Error> {
        {
            let mut shared = shared_in.write().await;
            if !shared.modem_bound || shared.sms_binding != binding || !shared.memory_available
                || shared.indication.is_none() || shared.incoming_sms_list.contains(&path) {
                return Ok(());
            }
            shared.incoming_sms_list.push(path.clone());
        }
        // Replacing callbacks can race a list refresh while the previous
        // path is still busy. Re-check that path on the new callbacks.
        loop {
            let callbacks = shared_in.read().await.sms_callbacks;
            let result = Self::deliver_incoming(&shared_in, &path, binding).await;
            let mut shared = shared_in.write().await;
            if shared.sms_binding == binding {
                if result.is_err() && shared.sms_callbacks != callbacks && shared.memory_available {
                    continue;
                }
                shared.incoming_sms_list.retain(|p| p != &path);
            }
            return result;
        }
    }

    async fn deliver_incoming(
        shared_in: &Arc<RwLock<RadioMessagingShared>>,
        path: &OwnedObjectPath,
        binding: u64,
    ) -> Result<(), Error> {
        let (conn, lock) = {
            let shared = shared_in.read().await;
            let modem = shared.modem_proxy.as_ref().ok_or(Error::noneopt())?;
            (modem.inner().connection().clone(), shared.incoming_sms_process_lock.clone())
        };
        let sms_proxy = SmsProxy::builder(&conn).path(path.clone()).build().await?;
        // Subscribe before checking the state to avoid dropping a completion.
        let mut stream = sms_proxy.receive_state_changed().await;
        let mut state = sms_proxy.state().await?;
        while state == RECEIVING {
            let event = timeout(Duration::from_secs(60), stream.next()).await?;
            state = event.ok_or(Error::noneopt())?.get().await?;
        }
        if state != RECEIVED { return Ok(()); }
        // Serialize the entire SMS including every segment and status report.
        let _guard = lock.lock().await;
        let pdu_type = sms_proxy.pdu_type().await?;
        if !matches!(pdu_type, mm_sms_pdu_type::DELIVER | mm_sms_pdu_type::STATUS_REPORT) {
            return Err(Error::new("Unsupported incoming SMS type"));
        }
        let number = sms_proxy.number().await?;
        let timestamp = sms_proxy.timestamp().await?;
        let smsc = sms_proxy.smsc().await.unwrap_or_default();
        // A sender's service centre is not our SIM's outbound SMSC.
        let smsc_prefix = build_smsc_prefix(&smsc);

        if pdu_type == mm_sms_pdu_type::STATUS_REPORT {
            let msg_ref = u8::try_from(sms_proxy.message_reference().await?)?;
            let discharge = sms_proxy.discharge_timestamp().await.unwrap_or_default();
            let delivery_state = u8::try_from(sms_proxy.delivery_state().await?)?;
            let pdu = sms_status_report_encode(
                msg_ref,
                number.as_str(),
                timestamp.as_str(),
                discharge.as_str(),
                delivery_state,
            )?;
            let full_pdu = format!("{smsc_prefix}{pdu}");
            let pdu_bytes = hex_to_bytes(&full_pdu)?;
            Self::deliver_pdu_and_wait_ack(shared_in, binding, &pdu_bytes, true).await?;
        } else {
            if !sms_proxy.data().await?.is_empty() {
                return Err(Error::new("Binary SMS retained in modem storage"));
            }
            let text = sms_proxy.text().await?;
            info!("Incoming text SMS");

            let pdus = sms_deliver_encode(number.as_str(), text.as_str(), timestamp.as_str())?;
            for pdu in pdus {
                let full_pdu = format!("{smsc_prefix}{pdu}");
                let pdu_bytes = hex_to_bytes(&full_pdu)?;
                Self::deliver_pdu_and_wait_ack(shared_in, binding, &pdu_bytes, false).await?;
            }
        }

        let shared = shared_in.read().await;
        if !shared.modem_bound || shared.sms_binding != binding {
            return Err(Error::new("Modem changed before SMS cleanup"));
        }
        shared.messaging_proxy.as_ref().ok_or(Error::noneopt())?.delete(path).await?;
        Ok(())
    }

    /* must be a spawned async task */
    async fn handle_cbm_received(
        shared_in: Arc<RwLock<RadioMessagingShared>>,
        path: OwnedObjectPath,
    ) -> Result<(), Error> {
        {
            let mut shared = shared_in.write().await;
            if shared.incoming_cbm_list.contains(&path) {
                return Ok(());
            }
            shared.incoming_cbm_list.push(path.clone());
        }

        let cbm_proxy = {
            let shared = shared_in.read().await;
            let conn = shared.modem_proxy.as_ref().ok_or(Error::noneopt())?.inner().connection();
            CbmProxy::builder(conn).path(path.clone()).build().await?
        };

        match cbm_proxy.state().await? {
            mm_cbm_state::RECEIVED => {}
            mm_cbm_state::RECEIVING => {
                let mut stream = cbm_proxy.receive_state_changed().await;
                loop {
                    let prop = stream.next().await;
                    match prop.ok_or(Error::noneopt())?.get().await? {
                        mm_cbm_state::RECEIVING => continue,
                        mm_cbm_state::RECEIVED => break,
                        s => {
                            warn!("Unexpected CBM '{path}' state: {s}");
                            return Ok(());
                        }
                    }
                }
            }
            _ => return Ok(()),
        }

        let channel = cbm_proxy.channel().await.unwrap_or(0) as u16;
        let msg_code = cbm_proxy.message_code().await.unwrap_or(0) as u16;
        let update = cbm_proxy.update().await.unwrap_or(0) as u8;
        let text = cbm_proxy.text().await.unwrap_or_default();

        info!("Received Cell Broadcast ch={} code={} upd={} ({} chars)", channel, msg_code, update, text.chars().count());

        let pages = cbm_pdu_encode(channel, msg_code, update, &text);
        let ind = shared_in.read().await.indication.clone();
        if let Some(ind) = ind {
            for page in pages {
                if let Err(e) = ind.newBroadcastSms(RadioIndicationType::UNSOLICITED, &page) {
                    error!("Failed to deliver broadcast SMS: {e}");
                }
            }
        }

        if let Some(cb_proxy) = shared_in.read().await.cb_proxy.clone() {
            let _ = cb_proxy.delete(&path).await;
        }
        Ok(())
    }

    async fn apply_cb_channels(shared_in: &Arc<RwLock<RadioMessagingShared>>) {
        let (cb_proxy, ranges) = {
            let shared = shared_in.read().await;
            let Some(cb) = shared.cb_proxy.clone() else {
                return;
            };
            let ranges: Vec<(u32, u32)> = if shared.cb_activated {
                shared
                    .cb_config
                    .iter()
                    .filter(|c| c.selected)
                    .map(|c| (c.fromServiceId.max(0) as u32, c.toServiceId.max(0) as u32))
                    .collect()
            } else {
                Vec::new()
            };
            (cb, ranges)
        };
        if let Err(e) = cb_proxy.set_channels(&ranges).await {
            warn!("CellBroadcast.SetChannels failed (may be unsupported by modem): {e}");
        }
    }
}

impl RadioMessaging {
    async fn send_gsm_sms(
        &self,
        serial: i32,
        message: &GsmSmsMessage,
        expect_more: bool,
    ) -> binder::Result<()> {
        let req = SmsTicket { serial, expect_more };
        let (resp, binding, messaging, default_smsc) = {
            let shared = shared!(&self);
            (shared.response.clone().ok_or(Error::noneopt())?, shared.sms_binding,
             shared.messaging_proxy.clone(), shared.smsc_address.clone())
        };
        let Some(messaging) = messaging else {
            answer_sms(&resp, &[req], RadioError::RADIO_NOT_AVAILABLE, 0);
            return Ok(());
        };
        let Ok(decoded) = sms_submit_decode(&message.pdu) else {
            answer_sms(&resp, &[req], RadioError::INVALID_ARGUMENTS, 0);
            return Ok(());
        };
        let smsc = if message.smscPdu.is_empty() || message.smscPdu == "00" {
            default_smsc
        } else {
            match address_from_pdu(&message.smscPdu, true) {
                Ok((number, n)) if n == message.smscPdu.len() => number,
                _ => {
                    answer_sms(&resp, &[req], RadioError::INVALID_ARGUMENTS, 0);
                    return Ok(());
                }
            }
        };
        let mut delivery_report = decoded.delivery_report_request;
        let (text, tickets) = if let Some(c) = decoded.concat.filter(|c| c.total_parts > 1) {
            if decoded.data.is_some() {
                answer_sms(&resp, &[req], RadioError::REQUEST_NOT_SUPPORTED, 0);
                return Ok(());
            }
            let key = (decoded.destination.clone(), c.ref_num, c.total_parts);
            let mut state = sharedmut!(&self);
            if state.sms_binding != binding || !state.modem_bound {
                drop(state);
                answer_sms(&resp, &[req], RadioError::RADIO_NOT_AVAILABLE, 0);
                return Ok(());
            }
            if !state.outgoing_multipart.contains_key(&key) {
                if state.outgoing_multipart.len() >= 32 {
                    drop(state);
                    answer_sms(&resp, &[req], RadioError::NO_RESOURCES, 0);
                    return Ok(());
                }
                let created = Instant::now();
                state.outgoing_multipart.insert(key.clone(), MultipartBuffer {
                    parts: BTreeMap::new(), delivery_report_request: false, created,
                    smsc: smsc.clone(),
                });
                let group = key.clone();
                let shared = self.shared.clone();
                let response = resp.clone();
                spawn(async move {
                    tokio::time::sleep(Duration::from_secs(20)).await;
                    let mut state = shared.write().await;
                    if state.outgoing_multipart.get(&group).is_some_and(|b| b.created == created) {
                        if let Some(buf) = state.outgoing_multipart.remove(&group) {
                            drop(state);
                            answer_sms(&response, &buf.finish().1, RadioError::GENERIC_FAILURE, 0);
                        }
                    }
                });
            }
            let buffer = state.outgoing_multipart.get_mut(&key).ok_or(Error::noneopt())?;
            match buffer.insert(c.seq_num, c.total_parts, decoded.text, req, delivery_report, &smsc) {
                Ok(false) => return Ok(()),
                Err(()) => {
                    let buf = state.outgoing_multipart.remove(&key).ok_or(Error::noneopt())?;
                    drop(state);
                    let (_, mut all) = buf.finish();
                    all.push(req);
                    answer_sms(&resp, &all, RadioError::INVALID_ARGUMENTS, 0);
                    return Ok(());
                }
                Ok(true) => {}
            }
            let buf = state.outgoing_multipart.remove(&key).ok_or(Error::noneopt())?;
            delivery_report = buf.delivery_report_request;
            buf.finish()
        } else {
            (decoded.text, vec![req])
        };
        let shared = self.shared.clone();
        spawn(async move {
            let result: Result<i32, Error> = async {
                let mut props = HashMap::<&str, Value<'_>>::new();
                props.insert("number", decoded.destination.into());
                if let Some(bytes) = decoded.data {
                    props.insert("data", Value::from(bytes));
                } else {
                    props.insert("text", text.into());
                }
                if delivery_report { props.insert("delivery-report-request", true.into()); }
                if !smsc.is_empty() { props.insert("smsc", smsc.into()); }
                if shared.read().await.sms_binding != binding { return Err(Error::noneopt()); }
                let path = messaging.create(props).await?;
                let sms = SmsProxy::builder(messaging.inner().connection()).path(path).build().await?;
                if shared.read().await.sms_binding != binding { return Err(Error::noneopt()); }
                sms.send().await?;
                Ok(sms.message_reference().await.unwrap_or(0) as i32)
            }.await;
            match result {
                Ok(reference) => answer_sms(&resp, &tickets, RadioError::NONE, reference),
                // A D-Bus timeout can also mean the modem already sent the
                // SMS. Do not request automatic retransmission on ambiguity.
                Err(_) => answer_sms(&resp, &tickets, RadioError::GENERIC_FAILURE, 0),
            }
        });
        Ok(())
    }

}

#[async_trait]
impl IRadioMessagingAsyncServer for RadioMessaging {
    async fn acknowledgeIncomingGsmSmsWithPdu(
        &self,
        serial: i32,
        success: bool,
        _ack_pdu: &str,
    ) -> binder::Result<()> {
        entry_check!(&self, serial, acknowledgeIncomingGsmSmsWithPduResponse);

        sharedmut!(&self).confirm_delivery(success);
        okay!(&self, serial, acknowledgeIncomingGsmSmsWithPduResponse)
    }

    async fn acknowledgeLastIncomingGsmSms(
        &self,
        serial: i32,
        success: bool,
        _cause: SmsAcknowledgeFailCause,
    ) -> binder::Result<()> {
        entry_check!(&self, serial, acknowledgeLastIncomingGsmSmsResponse);

        sharedmut!(&self).confirm_delivery(success);
        okay!(&self, serial, acknowledgeLastIncomingGsmSmsResponse)
    }

    async fn acknowledgeLastIncomingCdmaSms(
        &self,
        serial: i32,
        _sms_ack: &CdmaSmsAck,
    ) -> binder::Result<()> {
        not_implemented!(&self, serial, acknowledgeLastIncomingCdmaSmsResponse)
    }

    // A ModemManager object path has no SIM EF record index. Guessing
    // one can delete an unrelated message from another storage.
    async fn deleteSmsOnSim(&self, serial: i32, _index: i32) -> binder::Result<()> {
        not_implemented!(&self, serial, deleteSmsOnSimResponse)
    }

    async fn deleteSmsOnRuim(&self, serial: i32, _index: i32) -> binder::Result<()> {
        not_implemented!(&self, serial, deleteSmsOnRuimResponse)
    }

    async fn getGsmBroadcastConfig(&self, serial: i32) -> binder::Result<()> {
        entry_check!(&self, serial, getGsmBroadcastConfigResponse, def());
        let configs: Vec<GsmBroadcastSmsConfigInfo> = {
            let cb_proxy = shared!(&self).cb_proxy.clone();
            if let Some(cb) = cb_proxy {
                match cb.channels().await {
                    Ok(channels) if !channels.is_empty() => channels
                        .into_iter()
                        .map(|(from, to)| GsmBroadcastSmsConfigInfo {
                            fromServiceId: from as i32,
                            toServiceId: to as i32,
                            fromCodeScheme: 0,
                            toCodeScheme: 255,
                            selected: true,
                        })
                        .collect(),
                    _ => shared!(&self)
                        .cb_config
                        .iter()
                        .map(|c| GsmBroadcastSmsConfigInfo {
                            fromServiceId: c.fromServiceId,
                            toServiceId: c.toServiceId,
                            fromCodeScheme: c.fromCodeScheme,
                            toCodeScheme: c.toCodeScheme,
                            selected: c.selected,
                        })
                        .collect(),
                }
            } else {
                shared!(&self)
                    .cb_config
                    .iter()
                    .map(|c| GsmBroadcastSmsConfigInfo {
                        fromServiceId: c.fromServiceId,
                        toServiceId: c.toServiceId,
                        fromCodeScheme: c.fromCodeScheme,
                        toCodeScheme: c.toCodeScheme,
                        selected: c.selected,
                    })
                    .collect()
            }
        };
        okay!(&self, serial, getGsmBroadcastConfigResponse, &configs)
    }

    async fn getCdmaBroadcastConfig(&self, serial: i32) -> binder::Result<()> {
        not_implemented!(&self, serial, getCdmaBroadcastConfigResponse, def())
    }

    async fn getSmscAddress(&self, serial: i32) -> binder::Result<()> {
        entry_check!(&self, serial, getSmscAddressResponse, def());
        let smsc = shared!(&self).smsc_address.clone();
        okay!(&self, serial, getSmscAddressResponse, &smsc)
    }

    async fn responseAcknowledgement(&self) -> binder::Result<()> {
        Ok(())
    }

    async fn sendCdmaSms(&self, serial: i32, _sms: &CdmaSmsMessage) -> binder::Result<()> {
        not_implemented!(&self, serial, sendCdmaSmsResponse, &def())
    }

    async fn reportSmsMemoryStatus(&self, serial: i32, available: bool) -> binder::Result<()> {
        entry_check!(&self, serial, reportSmsMemoryStatusResponse);
        let retry = {
            let mut shared = sharedmut!(&self);
            let retry = available && !shared.memory_available;
            shared.memory_available = available;
            retry
        };
        if retry {
            let shared = self.shared.clone();
            spawn(async move { RadioMessagingShared::query_pending_sms(&shared).await });
        }
        okay!(&self, serial, reportSmsMemoryStatusResponse)
    }

    async fn sendCdmaSmsExpectMore(
        &self,
        serial: i32,
        _sms: &CdmaSmsMessage,
    ) -> binder::Result<()> {
        not_implemented!(&self, serial, sendCdmaSmsExpectMoreResponse, &def())
    }

    async fn sendImsSms(&self, serial: i32, _message: &ImsSmsMessage) -> binder::Result<()> {
        not_implemented!(&self, serial, sendImsSmsResponse, &def())
    }

    async fn sendSms(&self, serial: i32, message: &GsmSmsMessage) -> binder::Result<()> {
        entry_check!(&self, serial, sendSmsResponse, &def());
        self.send_gsm_sms(serial, message, false).await
    }

    async fn sendSmsExpectMore(&self, serial: i32, message: &GsmSmsMessage) -> binder::Result<()> {
        entry_check!(&self, serial, sendSmsExpectMoreResponse, &def());
        self.send_gsm_sms(serial, message, true).await
    }

    async fn setCdmaBroadcastActivation(&self, serial: i32, _activate: bool) -> binder::Result<()> {
        not_implemented!(&self, serial, setCdmaBroadcastActivationResponse)
    }

    async fn setCdmaBroadcastConfig(
        &self,
        serial: i32,
        _config_info: &[CdmaBroadcastSmsConfigInfo],
    ) -> binder::Result<()> {
        not_implemented!(&self, serial, setCdmaBroadcastConfigResponse)
    }

    async fn setGsmBroadcastActivation(&self, serial: i32, activate: bool) -> binder::Result<()> {
        entry_check!(&self, serial, setGsmBroadcastActivationResponse);
        sharedmut!(&self).cb_activated = activate;
        RadioMessagingShared::apply_cb_channels(&self.shared).await;
        okay!(&self, serial, setGsmBroadcastActivationResponse)
    }

    async fn setGsmBroadcastConfig(
        &self,
        serial: i32,
        config_info: &[GsmBroadcastSmsConfigInfo],
    ) -> binder::Result<()> {
        entry_check!(&self, serial, setGsmBroadcastConfigResponse);
        {
            let mut shared = sharedmut!(&self);
            shared.cb_config = config_info
                .iter()
                .map(|c| GsmBroadcastSmsConfigInfo {
                    fromServiceId: c.fromServiceId,
                    toServiceId: c.toServiceId,
                    fromCodeScheme: c.fromCodeScheme,
                    toCodeScheme: c.toCodeScheme,
                    selected: c.selected,
                })
                .collect();
        }
        RadioMessagingShared::apply_cb_channels(&self.shared).await;
        okay!(&self, serial, setGsmBroadcastConfigResponse)
    }

    async fn setSmscAddress(&self, serial: i32, smsc: &str) -> binder::Result<()> {
        entry_check!(&self, serial, setSmscAddressResponse);
        let cleaned = clean_smsc_number(smsc);
        info!("Updating SMSC address");
        sharedmut!(&self).smsc_address = cleaned;
        okay!(&self, serial, setSmscAddressResponse)
    }

    async fn writeSmsToRuim(
        &self,
        serial: i32,
        _cdma_sms: &CdmaSmsWriteArgs,
    ) -> binder::Result<()> {
        not_implemented!(&self, serial, writeSmsToRuimResponse, 0)
    }

    async fn writeSmsToSim(&self, serial: i32, _sms_write_args: &SmsWriteArgs) -> binder::Result<()> {
        not_implemented!(&self, serial, writeSmsToSimResponse, 0)
    }

    async fn setResponseFunctions(
        &self,
        radio_response: &binder::Strong<dyn IRadioMessagingResponse>,
        radio_indication: &binder::Strong<dyn IRadioMessagingIndication>,
    ) -> binder::Result<()> {
        info!("RadioMessaging: setResponseFunctions");

        {
            let mut shared = sharedmut!(&self);
            shared.incoming_sms_confirmation = None;
            shared.cancel_multipart();
            shared.sms_callbacks = shared.sms_callbacks.wrapping_add(1);
            shared.response = Some(radio_response.clone());
            shared.indication = Some(radio_indication.clone());
        }
        let shared = self.shared.clone();
        spawn(async move { RadioMessagingShared::query_pending_sms(&shared).await });
        Ok(())
    }
}

declare_async_iradio!(RadioMessaging, IRadioMessaging, BnRadioMessaging);
