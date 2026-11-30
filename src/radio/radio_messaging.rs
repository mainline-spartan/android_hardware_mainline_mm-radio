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
            mm_sms_storage,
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
    sync::{mpsc::Sender, Mutex, RwLock},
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
    zvariant::{ObjectPath, OwnedObjectPath, Value},
};

struct MultipartBuffer {
    parts: BTreeMap<u8, String>,
    delivery_report_request: bool,
    created: Instant,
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
    incoming_sms_confirmation: Option<Sender<bool>>,

    outgoing_multipart: HashMap<(String, u16, u8), MultipartBuffer>,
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
    if hex.len() % 2 != 0 {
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
    if trimmed.is_empty() {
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
        if let Ok((addr, _)) = address_from_pdu(unquoted, true) {
            if !addr.is_empty() {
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
        /* Setup shared structure */
        {
            let mut shared = block_on(shared_in.write());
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
                loop {
                    select! {
                        added = added_signal.next().fuse() => {
                            let added = added.ok_or(Error::noneopt())?;
                            let received = added.args()?.received;
                            if received {
                                let path = added.args()?.path;
                                spawn(Self::handle_message_received(shared_in_c.clone(), path.into()));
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
        shared.modem_bound = false;
        shared.modem_proxy = None;
        shared.messaging_proxy = None;
        shared.cb_proxy = None;
        Ok(())
    }

    async fn query_pending_sms(shared_in: &Arc<RwLock<RadioMessagingShared>>) -> Result<(), Error> {
        let shared = shared_in.read().await;
        let messages = shared.messaging_proxy.as_ref().ok_or(Error::noneopt())?.messages().await?;

        let conn = shared.modem_proxy.as_ref().ok_or(Error::noneopt())?.inner().connection();
        for path in messages {
            let sms_proxy = SmsProxy::builder(conn).path(path.clone()).build().await?;
            let state = sms_proxy.state().await?;
            if state == RECEIVED || state == RECEIVING {
                spawn(Self::handle_message_received(shared_in.clone(), path));
            }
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

    async fn delete_sms(
        shared_in: Arc<RwLock<RadioMessagingShared>>,
        path: OwnedObjectPath,
    ) -> Result<(), Error> {
        info!("Deleting SMS message: {path}");

        shared_in
            .as_ref()
            .read()
            .await
            .messaging_proxy
            .as_ref()
            .ok_or(Error::noneopt())?
            .delete(&path)
            .await?;
        Ok(())
    }

    async fn deliver_pdu_and_wait_ack(
        shared_in: &Arc<RwLock<RadioMessagingShared>>,
        path: &OwnedObjectPath,
        pdu_bytes: &[u8],
        is_status_report: bool,
    ) -> Result<(), Error> {
        let lock = shared_in.read().await.incoming_sms_process_lock.clone();
        loop {
            /* Lock, so multiple tasks won't report messages simultaneously */
            let _lock = lock.lock().await;
            let mut shared = shared_in.write().await;
            let ind = shared.indication.clone();
            if ind.is_none() {
                drop(shared);
                info!("No IRadio callbacks registered when reporting SMS: {path}, retry in 5 seconds...");
                tokio::time::sleep(Duration::from_secs(5)).await;
                continue;
            }
            let (sms_processed, mut wait_sms_processed) = tokio::sync::mpsc::channel::<bool>(1);
            shared.incoming_sms_confirmation = Some(sms_processed);
            let ind = ind.ok_or(Error::noneopt())?;
            if is_status_report {
                ind.newSmsStatusReport(RadioIndicationType::UNSOLICITED, pdu_bytes)?;
            } else {
                ind.newSms(RadioIndicationType::UNSOLICITED, pdu_bytes)?;
            }
            drop(shared);

            let result = timeout(Duration::from_secs(5), wait_sms_processed.recv()).await;
            if result.is_err() {
                error!("Timeout accepting incoming SMS: {path}");
                continue;
            }
            break;
        }
        Ok(())
    }

    /* must be a spawned async task */
    async fn handle_message_received(
        shared_in: Arc<RwLock<RadioMessagingShared>>,
        path: OwnedObjectPath,
    ) -> Result<(), Error> {
        /* Avoid duplicates */
        {
            let mut shared = shared_in.write().await;
            if shared.incoming_sms_list.contains(&path) {
                drop(shared);
                info!("SMS message '{path}' was already processed");
                return Ok(());
            }
            shared.incoming_sms_list.push(path.clone());
        }

        let sms_proxy = {
            let shared = shared_in.read().await;
            let conn = shared.modem_proxy.as_ref().ok_or(Error::noneopt())?.inner().connection();
            SmsProxy::builder(conn).path(path.clone()).build().await?
        };

        info!("New SMS message receiving: {path}");

        // Check current state before subscribing to changes to avoid missing already-RECEIVED SMS
        match sms_proxy.state().await? {
            RECEIVED => {}
            RECEIVING => {
                let mut stream = sms_proxy.receive_state_changed().await;
                loop {
                    let prop = stream.next().await;
                    match prop.ok_or(Error::noneopt())?.get().await? {
                        RECEIVING => continue,
                        RECEIVED => break,
                        s => {
                            error!("Unknown SMS '{path}' state: {s}");
                            return Ok(());
                        }
                    }
                }
            }
            s => {
                error!("Unexpected SMS '{path}' state: {s}");
                return Ok(());
            }
        }

        let number = sms_proxy.number().await?;
        let timestamp = sms_proxy.timestamp().await?;
        let smsc = sms_proxy.smsc().await.unwrap_or_default();
        if !smsc.is_empty() {
            let mut shared = shared_in.write().await;
            if shared.smsc_address.is_empty() {
                shared.smsc_address = smsc.clone();
            }
        }
        let smsc_prefix = build_smsc_prefix(&smsc);
        let pdu_type = sms_proxy.pdu_type().await.unwrap_or(mm_sms_pdu_type::DELIVER);

        if pdu_type == mm_sms_pdu_type::STATUS_REPORT {
            let msg_ref = sms_proxy.message_reference().await.unwrap_or(0) as u8;
            let discharge = sms_proxy.discharge_timestamp().await.unwrap_or_default();
            let delivery_state = sms_proxy.delivery_state().await.unwrap_or(0) as u8;
            let pdu = sms_status_report_encode(
                msg_ref,
                number.as_str(),
                timestamp.as_str(),
                discharge.as_str(),
                delivery_state,
            )?;
            let full_pdu = format!("{smsc_prefix}{pdu}");
            let pdu_bytes = hex_to_bytes(&full_pdu)?;
            Self::deliver_pdu_and_wait_ack(&shared_in, &path, &pdu_bytes, true).await?;
        } else {
            let text = sms_proxy.text().await?;
            info!("Received message from '{}' at '{}' ({} chars)", number, timestamp, text.chars().count());

            let pdus = sms_deliver_encode(number.as_str(), text.as_str(), timestamp.as_str())?;
            for pdu in pdus {
                let full_pdu = format!("{smsc_prefix}{pdu}");
                let pdu_bytes = hex_to_bytes(&full_pdu)?;
                Self::deliver_pdu_and_wait_ack(&shared_in, &path, &pdu_bytes, false).await?;
            }
        }

        Self::delete_sms(shared_in, path).await?;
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
        let respond_result = |resp: &Strong<dyn IRadioMessagingResponse>,
                              err: RadioError,
                              res: &SendSmsResult|
         -> binder::Result<()> {
            if expect_more {
                resp.sendSmsExpectMoreResponse(&respond(serial, err), res)
            } else {
                resp.sendSmsResponse(&respond(serial, err), res)
            }
        };

        let decoded = match sms_submit_decode(message.pdu.as_str()) {
            Ok(d) => d,
            Err(e) => {
                error!("Failed to decode SMS-SUBMIT PDU: {e:?}");
                if let Some(resp) = &shared!(&self).response {
                    let _ = respond_result(resp, RadioError::INVALID_ARGUMENTS, &def());
                }
                return Ok(());
            }
        };

        // Reassemble multipart SMS segments so ModemManager sends them as one concatenated SMS
        let (destination, final_text, final_data, dlr) = if let Some(concat) = decoded.concat {
            if concat.total_parts > 1 {
                let mut shared = sharedmut!(&self);
                let now = Instant::now();
                shared
                    .outgoing_multipart
                    .retain(|_, v| now.duration_since(v.created) < Duration::from_secs(60));

                let key = (decoded.destination.clone(), concat.ref_num, concat.total_parts);
                let entry = shared.outgoing_multipart.entry(key.clone()).or_insert_with(|| {
                    MultipartBuffer {
                        parts: BTreeMap::new(),
                        delivery_report_request: decoded.delivery_report_request,
                        created: now,
                    }
                });
                entry.parts.insert(concat.seq_num, decoded.text);
                entry.delivery_report_request |= decoded.delivery_report_request;

                if entry.parts.len() < concat.total_parts as usize {
                    info!(
                        "Buffered multipart SMS part {}/{} (ref={}) for '{}'",
                        concat.seq_num, concat.total_parts, concat.ref_num, decoded.destination
                    );
                    if let Some(resp) = &shared.response {
                        let sms_res = SendSmsResult {
                            messageRef: concat.ref_num as i32,
                            ackPDU: String::new(),
                            errorCode: 0,
                        };
                        let _ = respond_result(resp, RadioError::NONE, &sms_res);
                    }
                    return Ok(());
                }

                let completed = shared.outgoing_multipart.remove(&key);
                let (assembled, dlr) = match completed {
                    Some(buf) => (
                        buf.parts.into_values().collect::<String>(),
                        buf.delivery_report_request,
                    ),
                    None => (String::new(), decoded.delivery_report_request),
                };
                (decoded.destination, assembled, None, dlr)
            } else {
                (decoded.destination, decoded.text, decoded.data, decoded.delivery_report_request)
            }
        } else {
            (decoded.destination, decoded.text, decoded.data, decoded.delivery_report_request)
        };

        info!("Sending SMS to '{}' ({} chars, dlr={})", destination, final_text.chars().count(), dlr);

        let result: Result<(), Error> = async {
            let shared = shared!(&self);
            let messaging_proxy = shared.messaging_proxy.as_ref().ok_or(Error::noneopt())?;
            let smsc_override = clean_smsc_number(&message.smscPdu);
            let smsc_to_use = if !smsc_override.is_empty() {
                smsc_override
            } else {
                clean_smsc_number(&shared.smsc_address)
            };

            let mut sms_props: HashMap<&str, Value<'_>> = HashMap::new();
            sms_props.insert("number", destination.into());
            if let Some(bytes) = final_data {
                sms_props.insert("data", Value::from(bytes));
            } else {
                sms_props.insert("text", final_text.into());
            }
            if dlr {
                sms_props.insert("delivery-report-request", true.into());
            }
            if !smsc_to_use.is_empty() {
                sms_props.insert("smsc", smsc_to_use.into());
            }

            let path = messaging_proxy.create(sms_props).await?;
            info!("SMS created at {}", path.to_string());
            let conn = shared.modem_proxy.as_ref().ok_or(Error::noneopt())?.inner().connection();
            let sms_proxy = SmsProxy::builder(conn).path(path).build().await?;
            let shared_c = self.shared.clone();
            spawn(async move {
                let result: Result<(), Error> = async {
                    let status = sms_proxy.send().await;
                    let shared = shared_c.read().await;
                    let resp = shared.response.as_ref().ok_or(Error::noneopt())?;
                    if let Err(e) = status {
                        error!("Failed to send SMS: {}, {}", serial, e);
                        let err_res = SendSmsResult {
                            messageRef: 0,
                            ackPDU: String::new(),
                            errorCode: -1,
                        };
                        if expect_more {
                            resp.sendSmsExpectMoreResponse(
                                &respond(serial, RadioError::SMS_SEND_FAIL_RETRY),
                                &err_res,
                            )?;
                        } else {
                            resp.sendSmsResponse(
                                &respond(serial, RadioError::SMS_SEND_FAIL_RETRY),
                                &err_res,
                            )?;
                        }
                        return Ok(());
                    }
                    let msg_ref = sms_proxy.message_reference().await.unwrap_or(0) as i32;
                    let ok_res = SendSmsResult {
                        messageRef: msg_ref,
                        ackPDU: String::new(),
                        errorCode: 0,
                    };
                    info!("SMS sent: serial={}, ref={}", serial, msg_ref);
                    if expect_more {
                        resp.sendSmsExpectMoreResponse(
                            &respond(serial, RadioError::NONE),
                            &ok_res,
                        )?;
                    } else {
                        resp.sendSmsResponse(&respond(serial, RadioError::NONE), &ok_res)?;
                    }
                    Ok(())
                }
                .await;
                result.unwrap_or_else(|e| e.log());
            });

            Ok(())
        }
        .await;
        result?;

        Ok(())
    }
}

#[async_trait]
impl IRadioMessagingAsyncServer for RadioMessaging {
    async fn acknowledgeIncomingGsmSmsWithPdu(
        &self,
        serial: i32,
        _success: bool,
        _ack_pdu: &str,
    ) -> binder::Result<()> {
        entry_check!(&self, serial, acknowledgeIncomingGsmSmsWithPduResponse);

        let result: Result<(), Error> = async {
            let shared = shared!(&self);
            if let Some(confirmation) = &shared.incoming_sms_confirmation {
                let _ = confirmation.send(true).await;
            }
            Ok(())
        }
        .await;
        result?;

        okay!(&self, serial, acknowledgeIncomingGsmSmsWithPduResponse)
    }

    async fn acknowledgeLastIncomingGsmSms(
        &self,
        serial: i32,
        _success: bool,
        _cause: SmsAcknowledgeFailCause,
    ) -> binder::Result<()> {
        entry_check!(&self, serial, acknowledgeLastIncomingGsmSmsResponse);

        let result: Result<(), Error> = async {
            let shared = shared!(&self);
            if let Some(confirmation) = &shared.incoming_sms_confirmation {
                let _ = confirmation.send(true).await;
            }
            Ok(())
        }
        .await;
        result?;

        okay!(&self, serial, acknowledgeLastIncomingGsmSmsResponse)
    }

    async fn acknowledgeLastIncomingCdmaSms(
        &self,
        serial: i32,
        _sms_ack: &CdmaSmsAck,
    ) -> binder::Result<()> {
        not_implemented!(&self, serial, acknowledgeLastIncomingCdmaSmsResponse)
    }

    async fn deleteSmsOnSim(&self, serial: i32, index: i32) -> binder::Result<()> {
        entry_check!(&self, serial, deleteSmsOnSimResponse);
        let result: Result<(), Error> = async {
            let shared = shared!(&self);
            let messaging_proxy = shared.messaging_proxy.as_ref().ok_or(Error::noneopt())?;
            let path_str = format!("/org/freedesktop/ModemManager1/SMS/{index}");
            let path = ObjectPath::try_from(path_str.as_str())
                .map_err(|_| Error::new("Invalid SMS index"))?;
            messaging_proxy.delete(&path).await?;
            Ok(())
        }
        .await;
        if let Err(e) = result {
            error!("deleteSmsOnSim({index}) failed: {e:?}");
            if let Some(resp) = &shared!(&self).response {
                let _ = resp.deleteSmsOnSimResponse(&respond(serial, RadioError::GENERIC_FAILURE));
            }
            return Ok(());
        }
        okay!(&self, serial, deleteSmsOnSimResponse)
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
        sharedmut!(&self).memory_available = available;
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
        info!("Setting SMSC address: '{}'", cleaned);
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

    async fn writeSmsToSim(&self, serial: i32, sms_write_args: &SmsWriteArgs) -> binder::Result<()> {
        entry_check!(&self, serial, writeSmsToSimResponse, 0);
        let result: Result<i32, Error> = async {
            let decoded = sms_submit_decode(sms_write_args.pdu.as_str())?;
            let shared = shared!(&self);
            let messaging_proxy = shared.messaging_proxy.as_ref().ok_or(Error::noneopt())?;
            let smsc = clean_smsc_number(&sms_write_args.smsc);

            let mut sms_props: HashMap<&str, Value<'_>> = HashMap::new();
            sms_props.insert("number", decoded.destination.into());
            if let Some(bytes) = decoded.data {
                sms_props.insert("data", Value::from(bytes));
            } else {
                sms_props.insert("text", decoded.text.into());
            }
            if !smsc.is_empty() {
                sms_props.insert("smsc", smsc.into());
            }

            let path = messaging_proxy.create(sms_props).await?;
            let conn = shared.modem_proxy.as_ref().ok_or(Error::noneopt())?.inner().connection();
            let sms_proxy = SmsProxy::builder(conn).path(path.clone()).build().await?;
            sms_proxy.store(mm_sms_storage::SM).await?;

            let index = path
                .as_str()
                .rsplit('/')
                .next()
                .and_then(|s| s.parse::<i32>().ok())
                .unwrap_or(0);
            Ok(index)
        }
        .await;

        match result {
            Ok(index) => okay!(&self, serial, writeSmsToSimResponse, index),
            Err(e) => {
                error!("writeSmsToSim failed: {e:?}");
                if let Some(resp) = &shared!(&self).response {
                    let _ = resp.writeSmsToSimResponse(
                        &respond(serial, RadioError::GENERIC_FAILURE),
                        0,
                    );
                }
                Ok(())
            }
        }
    }

    async fn setResponseFunctions(
        &self,
        radio_response: &binder::Strong<dyn IRadioMessagingResponse>,
        radio_indication: &binder::Strong<dyn IRadioMessagingIndication>,
    ) -> binder::Result<()> {
        info!("RadioMessaging: setResponseFunctions");

        {
            let mut shared = sharedmut!(&self);
            shared.response = Some(radio_response.clone());
            shared.indication = Some(radio_indication.clone());
        }

        Ok(())
    }
}

declare_async_iradio!(RadioMessaging, IRadioMessaging, BnRadioMessaging);
