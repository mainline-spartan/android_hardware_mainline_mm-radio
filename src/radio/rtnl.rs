// SPDX-License-Identifier: GPL-3.0-only

//! Address and link setup of the modem's data interfaces over rtnetlink.
//!
//! A vendor process may not execute /system/bin/ip, and the netutils wrapper accepts neither
//! the qmapmux/mhi_hwip interface names nor "ip addr replace".

use std::ffi::CString;
use std::fs::File;
use std::io::{Error, ErrorKind, Read, Result, Write};
use std::net::IpAddr;
use std::os::fd::FromRawFd;

extern "C" {
    fn socket(domain: i32, ty: i32, protocol: i32) -> i32;
    fn setsockopt(fd: i32, level: i32, optname: i32, optval: *const Timeval, optlen: u32) -> i32;
    fn if_nametoindex(name: *const std::ffi::c_char) -> u32;
}

#[repr(C)]
struct Timeval {
    tv_sec: i64,
    tv_usec: i64,
}

const AF_NETLINK: i32 = 16;
const SOCK_RAW_CLOEXEC: i32 = 3 | 0o2000000;
const SOL_SOCKET: i32 = 1;
const SO_RCVTIMEO: i32 = 20;

const NLMSG_ERROR: u16 = 2;
const NLMSG_DONE: u16 = 3;
const RTM_NEWLINK: u16 = 16;
const RTM_NEWADDR: u16 = 20;
const RTM_DELADDR: u16 = 21;
const RTM_GETADDR: u16 = 22;

const NLM_F_REQUEST: u16 = 0x1;
const NLM_F_ACK: u16 = 0x4;
const NLM_F_REPLACE: u16 = 0x100;
const NLM_F_DUMP: u16 = 0x300;
const NLM_F_CREATE: u16 = 0x400;

const AF_INET: u8 = 2;
const AF_INET6: u8 = 10;
const IFA_ADDRESS: u16 = 1;
const IFA_LOCAL: u16 = 2;
const IFLA_MTU: u16 = 4;
const IFF_UP: u32 = 1;
const EADDRNOTAVAIL: i32 = 99;

const NLMSG_HDRLEN: usize = 16;
const IFADDRMSG_LEN: usize = 8;

pub struct Link {
    socket: File,
    index: u32,
    seq: u32,
}

impl Link {
    pub fn open(ifname: &str) -> Result<Link> {
        let name = CString::new(ifname)?;
        let index = unsafe { if_nametoindex(name.as_ptr()) };
        if index == 0 {
            return Err(Error::last_os_error());
        }
        let fd = unsafe { socket(AF_NETLINK, SOCK_RAW_CLOEXEC, 0) };
        if fd < 0 {
            return Err(Error::last_os_error());
        }
        let socket = unsafe { File::from_raw_fd(fd) };
        // The kernel answers at once; never hang the HAL if it does not.
        let timeout = Timeval { tv_sec: 2, tv_usec: 0 };
        let len = std::mem::size_of::<Timeval>() as u32;
        if unsafe { setsockopt(fd, SOL_SOCKET, SO_RCVTIMEO, &timeout, len) } < 0 {
            return Err(Error::last_os_error());
        }
        Ok(Link { socket, index, seq: 0 })
    }

    pub fn set_up(&mut self) -> Result<()> {
        self.set_link(IFF_UP, None)
    }

    /// Sets the MTU of an interface that is up.
    pub fn set_mtu(&mut self, mtu: u32) -> Result<()> {
        self.set_link(IFF_UP, Some(mtu))
    }

    pub fn set_down(&mut self) -> Result<()> {
        self.set_link(0, None)
    }

    /// Adds an address ("192.0.2.1/30"), or updates it if the interface has it.
    pub fn replace_address(&mut self, cidr: &str) -> Result<()> {
        let invalid = || Error::new(ErrorKind::InvalidInput, "invalid address");
        let (ip, prefix) = match cidr.split_once('/') {
            Some((ip, prefix)) => (ip, Some(prefix.parse::<u8>().map_err(|_| invalid())?)),
            None => (cidr, None),
        };
        let (family, bytes) = match ip.parse::<IpAddr>().map_err(|_| invalid())? {
            IpAddr::V4(a) => (AF_INET, a.octets().to_vec()),
            IpAddr::V6(a) => (AF_INET6, a.octets().to_vec()),
        };
        let bits = bytes.len() as u8 * 8;
        let prefix = prefix.unwrap_or(bits);
        if prefix > bits {
            return Err(invalid());
        }
        let mut body = vec![family, prefix, 0, 0];
        body.extend(self.index.to_ne_bytes());
        attribute(&mut body, IFA_LOCAL, &bytes);
        attribute(&mut body, IFA_ADDRESS, &bytes);
        self.request(RTM_NEWADDR, NLM_F_ACK | NLM_F_CREATE | NLM_F_REPLACE, &body).map(|_| ())
    }

    /// Removes every address of global scope.
    pub fn flush_addresses(&mut self) -> Result<()> {
        for address in self.request(RTM_GETADDR, NLM_F_DUMP, &[0; IFADDRMSG_LEN])? {
            if address.len() < IFADDRMSG_LEN
                || address[3] != 0
                || address[4..8] != self.index.to_ne_bytes()
            {
                continue;
            }
            match self.request(RTM_DELADDR, NLM_F_ACK, &address) {
                // Gone already: a primary IPv4 address takes its secondaries with it.
                Err(e) if e.raw_os_error() == Some(EADDRNOTAVAIL) => {}
                result => {
                    result?;
                }
            }
        }
        Ok(())
    }

    fn set_link(&mut self, flags: u32, mtu: Option<u32>) -> Result<()> {
        let mut body = vec![0; 4];
        body.extend(self.index.to_ne_bytes());
        body.extend(flags.to_ne_bytes());
        body.extend(IFF_UP.to_ne_bytes());
        if let Some(mtu) = mtu {
            attribute(&mut body, IFLA_MTU, &mtu.to_ne_bytes());
        }
        self.request(RTM_NEWLINK, NLM_F_ACK, &body).map(|_| ())
    }

    /// Sends one request and returns the bodies of the messages it is answered with.
    fn request(&mut self, kind: u16, flags: u16, body: &[u8]) -> Result<Vec<Vec<u8>>> {
        self.seq += 1;
        let mut message = Vec::with_capacity(NLMSG_HDRLEN + body.len());
        message.extend(((NLMSG_HDRLEN + body.len()) as u32).to_ne_bytes());
        message.extend(kind.to_ne_bytes());
        message.extend((flags | NLM_F_REQUEST).to_ne_bytes());
        message.extend(self.seq.to_ne_bytes());
        message.extend(0u32.to_ne_bytes());
        message.extend(body);
        self.socket.write_all(&message)?;

        let mut answer = Vec::new();
        let mut buffer = vec![0u8; 32768];
        loop {
            let length = self.socket.read(&mut buffer)?;
            let mut rest = &buffer[..length];
            if rest.is_empty() {
                return Err(ErrorKind::UnexpectedEof.into());
            }
            while rest.len() >= NLMSG_HDRLEN {
                let size = u32_at(rest, 0) as usize;
                if size < NLMSG_HDRLEN || size > rest.len() {
                    return Err(ErrorKind::InvalidData.into());
                }
                let body = &rest[NLMSG_HDRLEN..size];
                if u32_at(rest, 8) == self.seq {
                    match u16::from_ne_bytes([rest[4], rest[5]]) {
                        NLMSG_DONE => return Ok(answer),
                        NLMSG_ERROR if body.len() < 4 => {
                            return Err(ErrorKind::InvalidData.into());
                        }
                        NLMSG_ERROR => match u32_at(body, 0) as i32 {
                            0 => return Ok(answer),
                            code => return Err(Error::from_raw_os_error(-code)),
                        },
                        _ => answer.push(body.to_vec()),
                    }
                }
                rest = &rest[align(size).min(rest.len())..];
            }
        }
    }
}

fn u32_at(data: &[u8], at: usize) -> u32 {
    u32::from_ne_bytes([data[at], data[at + 1], data[at + 2], data[at + 3]])
}

fn align(size: usize) -> usize {
    (size + 3) & !3
}

fn attribute(body: &mut Vec<u8>, kind: u16, value: &[u8]) {
    body.extend(((4 + value.len()) as u16).to_ne_bytes());
    body.extend(kind.to_ne_bytes());
    body.extend(value);
    body.resize(align(body.len()), 0);
}
