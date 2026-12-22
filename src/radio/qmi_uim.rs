/*
 * QMI UIM client directly over Linux AF_QIPCRTR (QRTR) socket.
 * Talks to SDX55M QMI_UIM (service 0x0B) concurrently with ModemManager,
 * enabling ISIM/USIM app discovery, logical channels, APDU, and AKA auth for VoWiFi/IMS.
 */

use android_hardware_radio_sim::aidl::android::hardware::radio::sim::{
    AppStatus::*, IccIo::IccIo, IccIoResult::IccIoResult, PinState::PinState,
};
use log::{debug, warn};
use std::mem::{size_of, zeroed};

const AF_QIPCRTR: i32 = 42;
const SOCK_DGRAM: i32 = 2;
const SOL_SOCKET: i32 = 1;
const SO_RCVTIMEO: i32 = 20;
const SO_SNDTIMEO: i32 = 21;

const QRTR_PORT_CTRL: u32 = 0xFFFF_FFFE;
const QRTR_TYPE_NEW_SERVER: u32 = 4;
const QRTR_TYPE_NEW_LOOKUP: u32 = 10;

const QMI_SVC_UIM: u32 = 0x0B;

const UIM_READ_TRANSPARENT: u16 = 0x0020;
const UIM_READ_RECORD: u16 = 0x0021;
const UIM_GET_FILE_ATTRIBUTES: u16 = 0x0024;
const UIM_GET_CARD_STATUS: u16 = 0x002F;
const UIM_SEND_APDU: u16 = 0x003B;
const UIM_LOGICAL_CHANNEL: u16 = 0x003F;
const UIM_OPEN_LOGICAL_CHANNEL: u16 = 0x0042;

#[repr(C)]
#[derive(Clone, Copy)]
struct SockaddrQrtr {
    sq_family: u16,
    sq_node: u32,
    sq_port: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
struct Timeval {
    tv_sec: i64,
    tv_usec: i64,
}

extern "C" {
    fn clock_gettime(clk_id: i32, tp: *mut Timeval) -> i32;
    fn __system_property_get(name: *const u8, value: *mut u8) -> i32;
    fn __system_property_set(name: *const u8, value: *const u8) -> i32;
    fn socket(domain: i32, ty: i32, protocol: i32) -> i32;
    fn close(fd: i32) -> i32;
    fn getsockname(fd: i32, addr: *mut SockaddrQrtr, addrlen: *mut u32) -> i32;
    fn setsockopt(fd: i32, level: i32, optname: i32, optval: *const u8, optlen: u32) -> i32;
    fn sendto(
        fd: i32,
        buf: *const u8,
        len: usize,
        flags: i32,
        dest_addr: *const SockaddrQrtr,
        addrlen: u32,
    ) -> isize;
    fn recvfrom(
        fd: i32,
        buf: *mut u8,
        len: usize,
        flags: i32,
        src_addr: *mut SockaddrQrtr,
        addrlen: *mut u32,
    ) -> isize;
}

#[derive(Debug, Clone)]
pub struct QmiUimApp {
    pub app_type: i32,
    pub app_state: i32,
    pub aid: String,
    pub pin1: PinState,
    pub pin2: PinState,
}

pub fn hex_encode(bytes: &[u8]) -> String {
    const HEX: &[u8; 16] = b"0123456789abcdef";
    let mut s = String::with_capacity(bytes.len() * 2);
    for &b in bytes {
        s.push(HEX[(b >> 4) as usize] as char);
        s.push(HEX[(b & 0x0F) as usize] as char);
    }
    s
}

pub fn hex_decode(s: &str) -> Result<Vec<u8>, String> {
    let s = s.trim();
    if s.len() % 2 != 0 {
        return Err("odd hex length".into());
    }
    let mut out = Vec::with_capacity(s.len() / 2);
    let bytes = s.as_bytes();
    for i in (0..bytes.len()).step_by(2) {
        let hi = (bytes[i] as char)
            .to_digit(16)
            .ok_or_else(|| "invalid hex char".to_string())?;
        let lo = (bytes[i + 1] as char)
            .to_digit(16)
            .ok_or_else(|| "invalid hex char".to_string())?;
        out.push(((hi << 4) | lo) as u8);
    }
    Ok(out)
}

pub fn base64_encode(input: &[u8]) -> String {
    const TBL: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity((input.len() + 2) / 3 * 4);
    for chunk in input.chunks(3) {
        let b0 = chunk[0] as u32;
        let b1 = if chunk.len() > 1 { chunk[1] as u32 } else { 0 };
        let b2 = if chunk.len() > 2 { chunk[2] as u32 } else { 0 };
        let n = (b0 << 16) | (b1 << 8) | b2;
        out.push(TBL[((n >> 18) & 0x3F) as usize] as char);
        out.push(TBL[((n >> 12) & 0x3F) as usize] as char);
        out.push(if chunk.len() > 1 {
            TBL[((n >> 6) & 0x3F) as usize] as char
        } else {
            '='
        });
        out.push(if chunk.len() > 2 {
            TBL[(n & 0x3F) as usize] as char
        } else {
            '='
        });
    }
    out
}

pub fn base64_decode(input: &str) -> Result<Vec<u8>, String> {
    fn val(c: u8) -> Option<u32> {
        match c {
            b'A'..=b'Z' => Some((c - b'A') as u32),
            b'a'..=b'z' => Some((c - b'a' + 26) as u32),
            b'0'..=b'9' => Some((c - b'0' + 52) as u32),
            b'+' => Some(62),
            b'/' => Some(63),
            _ => None,
        }
    }
    let clean: Vec<u8> = input.bytes().filter(|b| !b.is_ascii_whitespace()).collect();
    if clean.len() % 4 != 0 {
        return Err("invalid base64 length".into());
    }
    let mut out = Vec::with_capacity(clean.len() / 4 * 3);
    for chunk in clean.chunks(4) {
        let pad = chunk.iter().filter(|&&b| b == b'=').count();
        let v0 = val(chunk[0]).ok_or("invalid base64")?;
        let v1 = val(chunk[1]).ok_or("invalid base64")?;
        let v2 = if chunk[2] == b'=' { 0 } else { val(chunk[2]).ok_or("invalid base64")? };
        let v3 = if chunk[3] == b'=' { 0 } else { val(chunk[3]).ok_or("invalid base64")? };
        let n = (v0 << 18) | (v1 << 12) | (v2 << 6) | v3;
        out.push(((n >> 16) & 0xFF) as u8);
        if pad < 2 {
            out.push(((n >> 8) & 0xFF) as u8);
        }
        if pad < 1 {
            out.push((n & 0xFF) as u8);
        }
    }
    Ok(out)
}

fn encode_tlvs(tlvs: &[(u8, &[u8])]) -> Vec<u8> {
    let mut buf = Vec::new();
    for &(t, v) in tlvs {
        buf.push(t);
        buf.extend_from_slice(&(v.len() as u16).to_le_bytes());
        buf.extend_from_slice(v);
    }
    buf
}

fn parse_tlvs(mut data: &[u8]) -> Vec<(u8, Vec<u8>)> {
    let mut out = Vec::new();
    while data.len() >= 3 {
        let t = data[0];
        let l = u16::from_le_bytes([data[1], data[2]]) as usize;
        data = &data[3..];
        if data.len() < l {
            break;
        }
        out.push((t, data[..l].to_vec()));
        data = &data[l..];
    }
    out
}

fn check_op_result(tlvs: &[(u8, Vec<u8>)]) -> Result<(), String> {
    for (t, v) in tlvs {
        if *t == 0x02 && v.len() >= 4 {
            let status = u16::from_le_bytes([v[0], v[1]]);
            let err = u16::from_le_bytes([v[2], v[3]]);
            if status != 0 {
                return Err(format!("QMI error status={status} code={err:#06x}"));
            }
            return Ok(());
        }
    }
    Ok(())
}

struct QrtrUimConn {
    fd: i32,
    uim_addr: SockaddrQrtr,
    tx: u16,
}

impl Drop for QrtrUimConn {
    fn drop(&mut self) {
        if self.fd >= 0 {
            unsafe {
                close(self.fd);
            }
        }
    }
}

impl QrtrUimConn {
    fn connect() -> Result<Self, String> {
        let fd = unsafe { socket(AF_QIPCRTR, SOCK_DGRAM, 0) };
        if fd < 0 {
            return Err(format!(
                "socket(AF_QIPCRTR) failed: {}",
                std::io::Error::last_os_error()
            ));
        }

        let tv = Timeval {
            tv_sec: 5,
            tv_usec: 0,
        };
        unsafe {
            setsockopt(
                fd,
                SOL_SOCKET,
                SO_RCVTIMEO,
                (&tv as *const Timeval).cast::<u8>(),
                size_of::<Timeval>() as u32,
            );
            setsockopt(
                fd,
                SOL_SOCKET,
                SO_SNDTIMEO,
                (&tv as *const Timeval).cast::<u8>(),
                size_of::<Timeval>() as u32,
            );
        }

        let mut local: SockaddrQrtr = unsafe { zeroed() };
        let mut local_len = size_of::<SockaddrQrtr>() as u32;
        if unsafe { getsockname(fd, &mut local, &mut local_len) } < 0 {
            let e = std::io::Error::last_os_error();
            unsafe { close(fd) };
            return Err(format!("getsockname(QRTR) failed: {e}"));
        }

        let ctrl_addr = SockaddrQrtr {
            sq_family: AF_QIPCRTR as u16,
            sq_node: local.sq_node,
            sq_port: QRTR_PORT_CTRL,
        };

        // struct qrtr_ctrl_pkt: cmd(u32), service(u32), instance(u32), node(u32), port(u32)
        let mut lookup = [0u8; 20];
        lookup[0..4].copy_from_slice(&QRTR_TYPE_NEW_LOOKUP.to_le_bytes());
        lookup[4..8].copy_from_slice(&QMI_SVC_UIM.to_le_bytes());
        let sent = unsafe {
            sendto(
                fd,
                lookup.as_ptr(),
                lookup.len(),
                0,
                &ctrl_addr,
                size_of::<SockaddrQrtr>() as u32,
            )
        };
        if sent < 0 {
            let e = std::io::Error::last_os_error();
            unsafe { close(fd) };
            return Err(format!("sendto(QRTR NEW_LOOKUP) failed: {e}"));
        }

        let mut found: Option<SockaddrQrtr> = None;
        let mut buf = [0u8; 512];
        for _ in 0..16 {
            let mut src: SockaddrQrtr = unsafe { zeroed() };
            let mut srclen = size_of::<SockaddrQrtr>() as u32;
            let n = unsafe {
                recvfrom(
                    fd,
                    buf.as_mut_ptr(),
                    buf.len(),
                    0,
                    &mut src,
                    &mut srclen,
                )
            };
            if n < 0 {
                let e = std::io::Error::last_os_error();
                unsafe { close(fd) };
                return Err(format!("recvfrom(QRTR NEW_SERVER) failed: {e}"));
            }
            if n >= 20 && src.sq_port == QRTR_PORT_CTRL {
                let cmd = u32::from_le_bytes([buf[0], buf[1], buf[2], buf[3]]);
                if cmd == QRTR_TYPE_NEW_SERVER {
                    let svc = u32::from_le_bytes([buf[4], buf[5], buf[6], buf[7]]);
                    let node = u32::from_le_bytes([buf[12], buf[13], buf[14], buf[15]]);
                    let port = u32::from_le_bytes([buf[16], buf[17], buf[18], buf[19]]);
                    if node == 0 && port == 0 {
                        break;
                    }
                    if svc == QMI_SVC_UIM {
                        let addr = SockaddrQrtr {
                            sq_family: AF_QIPCRTR as u16,
                            sq_node: node,
                            sq_port: port,
                        };
                        // Prefer node 3 (SDX55M) if multiple, otherwise first
                        if found.is_none() || node == 3 {
                            found = Some(addr);
                        }
                    }
                }
            }
        }

        let uim_addr = match found {
            Some(a) => a,
            None => {
                unsafe { close(fd) };
                return Err("QMI_UIM (0x0B) not found on QRTR".into());
            }
        };
        debug!(
            "qmi_uim: connected via QRTR node={} port={}",
            uim_addr.sq_node, uim_addr.sq_port
        );
        Ok(Self {
            fd,
            uim_addr,
            tx: 1,
        })
    }

    fn uim_request(
        &mut self,
        msg_id: u16,
        tlvs: &[(u8, &[u8])],
    ) -> Result<Vec<(u8, Vec<u8>)>, String> {
        let tx = self.tx;
        self.tx = self.tx.wrapping_add(1).max(1);
        let tlv_bytes = encode_tlvs(tlvs);

        let mut sdu = Vec::with_capacity(7 + tlv_bytes.len());
        sdu.push(0x00); // request
        sdu.extend_from_slice(&tx.to_le_bytes());
        sdu.extend_from_slice(&msg_id.to_le_bytes());
        sdu.extend_from_slice(&(tlv_bytes.len() as u16).to_le_bytes());
        sdu.extend_from_slice(&tlv_bytes);

        let sent = unsafe {
            sendto(
                self.fd,
                sdu.as_ptr(),
                sdu.len(),
                0,
                &self.uim_addr,
                size_of::<SockaddrQrtr>() as u32,
            )
        };
        if sent < 0 {
            return Err(format!(
                "sendto(UIM {msg_id:#06x}) failed: {}",
                std::io::Error::last_os_error()
            ));
        }

        let mut buf = [0u8; 4096];
        for _ in 0..32 {
            let mut src: SockaddrQrtr = unsafe { zeroed() };
            let mut srclen = size_of::<SockaddrQrtr>() as u32;
            let n = unsafe {
                recvfrom(
                    self.fd,
                    buf.as_mut_ptr(),
                    buf.len(),
                    0,
                    &mut src,
                    &mut srclen,
                )
            };
            if n < 0 {
                return Err(format!(
                    "recvfrom(UIM {msg_id:#06x}) failed: {}",
                    std::io::Error::last_os_error()
                ));
            }
            let len = n as usize;
            if len >= 7 && src.sq_node == self.uim_addr.sq_node && src.sq_port == self.uim_addr.sq_port
            {
                let flags = buf[0];
                let rtx = u16::from_le_bytes([buf[1], buf[2]]);
                let rmsg = u16::from_le_bytes([buf[3], buf[4]]);
                let rlen = u16::from_le_bytes([buf[5], buf[6]]) as usize;
                if flags == 0x02 && rtx == tx && rmsg == msg_id && len >= 7 + rlen {
                    let parsed = parse_tlvs(&buf[7..7 + rlen]);
                    check_op_result(&parsed)?;
                    return Ok(parsed);
                }
            }
        }
        Err(format!("timed out waiting for UIM {msg_id:#06x} response"))
    }
}

fn map_pin_state(qmi_pin: u8) -> PinState {
    match qmi_pin {
        1 => PinState::ENABLED_NOT_VERIFIED,
        2 => PinState::ENABLED_VERIFIED,
        3 => PinState::DISABLED,
        4 => PinState::ENABLED_BLOCKED,
        5 => PinState::ENABLED_PERM_BLOCKED,
        _ => PinState::UNKNOWN,
    }
}

fn map_app_state(qmi_state: u8) -> i32 {
    match qmi_state {
        1 => APP_STATE_DETECTED,
        2 => APP_STATE_PIN,
        3 => APP_STATE_PUK,
        4 => APP_STATE_SUBSCRIPTION_PERSO,
        5 => APP_STATE_PUK,
        7 => APP_STATE_READY,
        _ => APP_STATE_UNKNOWN,
    }
}

fn parse_card_status_tlv(v: &[u8]) -> Result<Vec<QmiUimApp>, String> {
    if v.len() < 9 {
        return Err("short card status TLV".into());
    }
    let num_cards = v[8];
    let mut pos = 9usize;
    if num_cards == 0 {
        return Ok(Vec::new());
    }
    if pos + 6 > v.len() {
        return Err("truncated card 0".into());
    }
    pos += 5;
    let num_apps = v[pos] as usize;
    pos += 1;

    let mut apps = Vec::with_capacity(num_apps);
    let mut usim_ready = false;
    for _ in 0..num_apps {
        if pos + 7 > v.len() {
            break;
        }
        let app_type = v[pos] as i32;
        let app_state = map_app_state(v[pos + 1]);
        if (app_type == APP_TYPE_USIM || app_type == APP_TYPE_SIM) && app_state == APP_STATE_READY {
            usim_ready = true;
        }
        pos += 6;
        let aid_len = v[pos] as usize;
        pos += 1;
        if pos + aid_len + 7 > v.len() {
            break;
        }
        let aid = hex_encode(&v[pos..pos + aid_len]);
        pos += aid_len;
        let pin1 = map_pin_state(v[pos + 1]);
        let pin2 = map_pin_state(v[pos + 4]);
        pos += 7;
        apps.push(QmiUimApp {
            app_type,
            app_state,
            aid,
            pin1,
            pin2,
        });
    }
    // Non-provisioning ISIM is reported as DETECTED by QMI until selected;
    // Android IsimUiccRecords waits for APP_STATE_READY before reading EF_IMPI/IMPU/DOMAIN.
    if usim_ready {
        for app in &mut apps {
            if app.app_type == APP_TYPE_ISIM && app.app_state == APP_STATE_DETECTED {
                app.app_state = APP_STATE_READY;
            }
        }
    }
    Ok(apps)
}

pub async fn get_card_apps() -> Result<Vec<QmiUimApp>, String> {
    tokio::task::spawn_blocking(|| {
        let mut conn = QrtrUimConn::connect()?;
        let tlvs = conn.uim_request(UIM_GET_CARD_STATUS, &[])?;
        let cs_tlv = tlvs
            .iter()
            .find(|(t, _)| *t == 0x10)
            .map(|(_, v)| v.as_slice())
            .ok_or_else(|| "missing Card Status TLV 0x10".to_string())?;
        parse_card_status_tlv(cs_tlv)
    })
    .await
    .map_err(|e| format!("join error: {e}"))?
}

impl QrtrUimConn {
    fn open_channel(&mut self, aid_bytes: &[u8], p2: i32) -> Result<(i32, Vec<u8>), String> {
        let mut aid_tlv = Vec::with_capacity(1 + aid_bytes.len());
        aid_tlv.push(aid_bytes.len() as u8);
        aid_tlv.extend_from_slice(aid_bytes);
        let slot = [1u8];
        let mut req = vec![(0x01, slot.as_slice()), (0x10, aid_tlv.as_slice())];
        let fci_buf: [u8; 1];
        if p2 > 0 {
            let fci = match p2 {
                0x04 => 2, // FCP
                0x08 => 1, // FMD
                0x0C => 0, // NO_DATA
                _ => 3,    // FCI
            };
            fci_buf = [fci];
            req.push((0x11, fci_buf.as_slice()));
        }
        let tlvs = self.uim_request(UIM_OPEN_LOGICAL_CHANNEL, &req)?;
        let ch = tlvs
            .iter()
            .find(|(t, v)| *t == 0x10 && !v.is_empty())
            .map(|(_, v)| v[0] as i32)
            .ok_or_else(|| "missing Channel ID TLV 0x10".to_string())?;
        let mut select_resp = Vec::new();
        if let Some((_, v)) = tlvs.iter().find(|(t, _)| *t == 0x12) {
            if !v.is_empty() {
                let n = v[0] as usize;
                if v.len() >= 1 + n {
                    select_resp.extend_from_slice(&v[1..1 + n]);
                }
            }
        }
        if let Some((_, sw)) = tlvs.iter().find(|(t, v)| *t == 0x11 && v.len() >= 2) {
            select_resp.push(sw[0]);
            select_resp.push(sw[1]);
        }
        Ok((ch, select_resp))
    }

    fn close_channel(&mut self, channel_id: i32) -> Result<(), String> {
        let slot = [1u8];
        let ch = [channel_id as u8];
        let _ = self.uim_request(UIM_LOGICAL_CHANNEL, &[(0x01, &slot), (0x11, &ch)])?;
        Ok(())
    }

    fn transmit_apdu(&mut self, channel_id: u8, apdu: &[u8]) -> Result<(u8, u8, Vec<u8>), String> {
        let slot = [1u8];
        let mut apdu_tlv = Vec::with_capacity(2 + apdu.len());
        apdu_tlv.extend_from_slice(&(apdu.len() as u16).to_le_bytes());
        apdu_tlv.extend_from_slice(apdu);
        let ch = [channel_id];
        let mut req = vec![(0x01, slot.as_slice()), (0x02, apdu_tlv.as_slice())];
        if channel_id > 0 {
            req.push((0x10, ch.as_slice()));
        }
        let tlvs = self.uim_request(UIM_SEND_APDU, &req)?;
        let resp_tlv = tlvs
            .iter()
            .find(|(t, v)| *t == 0x10 && v.len() >= 2)
            .map(|(_, v)| v.as_slice())
            .ok_or_else(|| "missing APDU Response TLV 0x10".to_string())?;
        let resp_len = u16::from_le_bytes([resp_tlv[0], resp_tlv[1]]) as usize;
        if resp_tlv.len() < 2 + resp_len || resp_len < 2 {
            return Err("truncated APDU response".into());
        }
        let raw = &resp_tlv[2..2 + resp_len];
        let sw1 = raw[raw.len() - 2];
        let sw2 = raw[raw.len() - 1];
        let data = raw[..raw.len() - 2].to_vec();
        Ok((sw1, sw2, data))
    }
}

pub async fn open_logical_channel(aid_hex: &str, p2: i32) -> Result<(i32, Vec<u8>), String> {
    let aid_bytes = hex_decode(aid_hex)?;
    tokio::task::spawn_blocking(move || {
        let mut conn = QrtrUimConn::connect()?;
        conn.open_channel(&aid_bytes, p2)
    })
    .await
    .map_err(|e| format!("join error: {e}"))?
}

pub async fn close_logical_channel(channel_id: i32) -> Result<(), String> {
    tokio::task::spawn_blocking(move || {
        let mut conn = QrtrUimConn::connect()?;
        conn.close_channel(channel_id)
    })
    .await
    .map_err(|e| format!("join error: {e}"))?
}

pub async fn send_apdu(channel_id: u8, apdu: Vec<u8>) -> Result<(u8, u8, Vec<u8>), String> {
    tokio::task::spawn_blocking(move || {
        let mut conn = QrtrUimConn::connect()?;
        conn.transmit_apdu(channel_id, &apdu)
    })
    .await
    .map_err(|e| format!("join error: {e}"))?
}

fn boottime_secs() -> i64 {
    let mut ts = Timeval { tv_sec: 0, tv_usec: 0 };
    if unsafe { clock_gettime(7, &mut ts) } == 0 {
        ts.tv_sec
    } else {
        0
    }
}

fn get_prop_c(name_nul: &[u8]) -> String {
    let mut buf = [0u8; 92];
    let n = unsafe { __system_property_get(name_nul.as_ptr(), buf.as_mut_ptr()) };
    if n <= 0 {
        return String::new();
    }
    let len = (n as usize).min(buf.len() - 1);
    String::from_utf8_lossy(&buf[..len]).into_owned()
}

fn set_prop_c(name_nul: &[u8], val: &str) {
    let mut v = Vec::with_capacity(val.len() + 1);
    v.extend_from_slice(val.as_bytes());
    v.push(0);
    unsafe {
        __system_property_set(name_nul.as_ptr(), v.as_ptr());
    }
}

fn coordinate_vowifi_handover() {
    let deadline = boottime_secs() + 20;
    if deadline <= 20 {
        return;
    }
    set_prop_c(b"vendor.rmx.vowifi.hold\0", &deadline.to_string());
    for _ in 0..18 {
        let st = get_prop_c(b"vendor.rmx.ims.state\0");
        if !matches!(
            st.as_str(),
            "waiting" | "address_sent" | "wwan_registering" | "wwan_registered" | "wwan_voice_available" | "stopping"
        ) {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(50));
    }
}

pub async fn sim_authenticate(
    auth_context: i32,
    auth_data_b64: &str,
    aid_hex: &str,
) -> Result<(u8, u8, String), String> {
    let challenge = base64_decode(auth_data_b64)?;
    if challenge.len() > 255 {
        return Err("auth_data too long".into());
    }
    let aid_bytes = hex_decode(aid_hex)?;
    tokio::task::spawn_blocking(move || {
        if (auth_context == 128 || auth_context == 129)
            && aid_bytes.starts_with(&[0xA0, 0x00, 0x00, 0x00, 0x87, 0x10, 0x02])
        {
            coordinate_vowifi_handover();
        }
        let mut conn = QrtrUimConn::connect()?;
        let effective_aid = if aid_bytes.is_empty() {
            let tlvs = conn.uim_request(UIM_GET_CARD_STATUS, &[])?;
            let cs_tlv = tlvs
                .iter()
                .find(|(t, _)| *t == 0x10)
                .map(|(_, v)| v.as_slice())
                .ok_or_else(|| "missing Card Status TLV 0x10".to_string())?;
            let apps = parse_card_status_tlv(cs_tlv)?;
            let usim_aid = apps
                .into_iter()
                .find(|a| {
                    (a.app_type == APP_TYPE_USIM || a.app_type == APP_TYPE_SIM)
                        && a.app_state == APP_STATE_READY
                })
                .map(|a| a.aid)
                .ok_or_else(|| "no ready USIM/SIM AID for sim_authenticate".to_string())?;
            hex_decode(&usim_aid)?
        } else {
            aid_bytes
        };

        let (ch, _) = conn.open_channel(&effective_aid, 0)?;
        let cla = if ch <= 3 {
            (ch as u8) & 0x03
        } else {
            0x40 | (((ch - 4) as u8) & 0x0F)
        };
        let mut apdu = Vec::with_capacity(6 + challenge.len());
        apdu.push(cla);
        apdu.push(0x88); // INS: AUTHENTICATE
        apdu.push(0x00); // P1
        apdu.push((auth_context & 0xFF) as u8); // P2
        apdu.push(challenge.len() as u8);
        apdu.extend_from_slice(&challenge);
        apdu.push(0x00); // Le = 256 max

        let auth_res = (|| -> Result<(u8, u8, Vec<u8>), String> {
            let (mut sw1, mut sw2, mut chunk) = conn.transmit_apdu(ch as u8, &apdu)?;
            if sw1 == 0x6C {
                if let Some(last) = apdu.last_mut() {
                    *last = sw2;
                }
                (sw1, sw2, chunk) = conn.transmit_apdu(ch as u8, &apdu)?;
            }
            let mut full_data = chunk;
            for _ in 0..8 {
                if sw1 != 0x61 {
                    break;
                }
                let get_resp = [cla, 0xC0, 0x00, 0x00, sw2];
                let (rsw1, rsw2, rchunk) = conn.transmit_apdu(ch as u8, &get_resp)?;
                sw1 = rsw1;
                sw2 = rsw2;
                full_data.extend_from_slice(&rchunk);
            }
            Ok((sw1, sw2, full_data))
        })();

        if let Err(e) = conn.close_channel(ch) {
            warn!("qmi_uim: close_channel({ch}) after auth failed: {e}");
        }
        let (sw1, sw2, data) = auth_res?;
        Ok((sw1, sw2, base64_encode(&data)))
    })
    .await
    .map_err(|e| format!("join error: {e}"))?
}

pub async fn icc_io(icc_io: &IccIo) -> Result<IccIoResult, String> {
    let cmd = icc_io.command;
    let file_id = icc_io.fileId as u16;
    let mut path_bytes = if icc_io.path.is_empty() {
        Vec::new()
    } else {
        hex_decode(&icc_io.path)?
    };
    // QMI UIM File Path encodes each 16-bit DF/MF ID in little-endian order (e.g. 3F007FFF -> 003FFF7F)
    for chunk in path_bytes.chunks_exact_mut(2) {
        chunk.swap(0, 1);
    }
    let aid_bytes = if icc_io.aid.is_empty() {
        Vec::new()
    } else {
        hex_decode(&icc_io.aid)?
    };
    let p1 = icc_io.p1 as u16;
    let p2 = icc_io.p2 as u16;
    let p3 = icc_io.p3 as u16;

    tokio::task::spawn_blocking(move || {
        let mut conn = QrtrUimConn::connect()?;
        let mut sess = Vec::with_capacity(2 + aid_bytes.len());
        if aid_bytes.is_empty() {
            sess.push(0u8); // PRIMARY_GW_PROVISIONING
            sess.push(0u8);
        } else {
            sess.push(4u8); // NONPROVISIONING_SLOT_1
            sess.push(aid_bytes.len() as u8);
            sess.extend_from_slice(&aid_bytes);
        }

        let mut file_tlv = Vec::with_capacity(3 + path_bytes.len());
        file_tlv.extend_from_slice(&file_id.to_le_bytes());
        file_tlv.push(path_bytes.len() as u8);
        file_tlv.extend_from_slice(&path_bytes);

        match cmd {
            0xB0 => {
                // READ_BINARY -> Read Transparent
                let offset = (p1 << 8) | p2;
                let mut rd = [0u8; 4];
                rd[0..2].copy_from_slice(&offset.to_le_bytes());
                rd[2..4].copy_from_slice(&p3.to_le_bytes());
                let tlvs = conn.uim_request(
                    UIM_READ_TRANSPARENT,
                    &[(0x01, &sess), (0x02, &file_tlv), (0x03, &rd)],
                )?;
                let data = tlvs
                    .iter()
                    .find(|(t, _)| *t == 0x11)
                    .and_then(|(_, v)| {
                        if v.len() >= 2 {
                            let n = u16::from_le_bytes([v[0], v[1]]) as usize;
                            if v.len() >= 2 + n {
                                return Some(&v[2..2 + n]);
                            }
                        }
                        None
                    })
                    .unwrap_or(&[]);
                Ok(IccIoResult {
                    sw1: 0x90,
                    sw2: 0x00,
                    simResponse: hex_encode(data),
                })
            }
            0xB2 => {
                // READ_RECORD -> Read Record
                let mut rd = [0u8; 4];
                rd[0..2].copy_from_slice(&p1.to_le_bytes());
                rd[2..4].copy_from_slice(&p3.to_le_bytes());
                let tlvs = conn.uim_request(
                    UIM_READ_RECORD,
                    &[(0x01, &sess), (0x02, &file_tlv), (0x03, &rd)],
                )?;
                let data = tlvs
                    .iter()
                    .find(|(t, _)| *t == 0x11)
                    .and_then(|(_, v)| {
                        if v.len() >= 2 {
                            let n = u16::from_le_bytes([v[0], v[1]]) as usize;
                            if v.len() >= 2 + n {
                                return Some(&v[2..2 + n]);
                            }
                        }
                        None
                    })
                    .unwrap_or(&[]);
                Ok(IccIoResult {
                    sw1: 0x90,
                    sw2: 0x00,
                    simResponse: hex_encode(data),
                })
            }
            0xC0 => {
                // GET_RESPONSE -> Get File Attributes -> 15-byte GSM-style EF header for IccFileHandler
                let tlvs =
                    conn.uim_request(UIM_GET_FILE_ATTRIBUTES, &[(0x01, &sess), (0x02, &file_tlv)])?;
                let attr = tlvs
                    .iter()
                    .find(|(t, v)| *t == 0x11 && v.len() >= 9)
                    .map(|(_, v)| v.as_slice())
                    .ok_or_else(|| "missing File Attributes TLV 0x11".to_string())?;
                let fsize = u16::from_le_bytes([attr[0], attr[1]]);
                let fid = u16::from_le_bytes([attr[2], attr[3]]);
                let ftype = attr[4];
                let rec_size = u16::from_le_bytes([attr[5], attr[6]]);
                let mut resp = [0u8; 15];
                resp[2..4].copy_from_slice(&fsize.to_be_bytes());
                resp[4..6].copy_from_slice(&fid.to_be_bytes());
                resp[6] = 0x04; // TYPE_EF
                resp[13] = match ftype {
                    0 => 0x00, // TRANSPARENT
                    1 => 0x03, // CYCLIC
                    2 => 0x01, // LINEAR_FIXED
                    _ => 0x00,
                };
                resp[14] = rec_size as u8;
                Ok(IccIoResult {
                    sw1: 0x90,
                    sw2: 0x00,
                    simResponse: hex_encode(&resp),
                })
            }
            _ => Err(format!("unsupported icc_io cmd {cmd:#x}")),
        }
    })
    .await
    .map_err(|e| format!("join error: {e}"))?
}
