use std::fs::{self, File, OpenOptions};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};

use crate::error::{Error, Result};

const VID: u16 = 0x32AC;
const USAGE_PAGE: &[u8] = &[0x06, 0x60, 0xFF];
const PACKET_LEN: usize = 32;

// Framework EC LED HID protocol — values must match firmware enum
const CMD: u8 = 0xFC;
const SUB_CLEAR_FULL: u8 = 0x01;
const SUB_TOGGLE_FULL: u8 = 0x02;
const SUB_ENABLE_FULL: u8 = 0x03;
const SUB_DISABLE_FULL: u8 = 0x04;
const SUB_CLEAR_KEY: u8 = 0x05;
const SUB_TOGGLE_KEY: u8 = 0x06;
const SUB_ENABLE_KEY: u8 = 0x07;
const SUB_DISABLE_KEY: u8 = 0x08;
const SUB_SET_KEY: u8 = 0x09;

pub struct Device {
    file: File,
}

impl Device {
    pub fn open(path: &Path) -> Result<Self> {
        let file = OpenOptions::new()
            .read(true)
            .write(true)
            .open(path)
            .map_err(|e| {
                Error::io(
                    format!(
                        "opening {} (try running as root or adding user to input group)",
                        path.display()
                    ),
                    e,
                )
            })?;
        Ok(Self { file })
    }

    pub fn find_and_open() -> Result<Self> {
        let path = find_device()?;
        Self::open(&path)
    }

    fn send(&mut self, packet: &[u8; PACKET_LEN], command: &'static str) -> Result<()> {
        self.file
            .write_all(packet)
            .map_err(|e| Error::io("writing HID packet", e))?;

        let mut resp = [0u8; PACKET_LEN];
        self.file
            .read_exact(&mut resp)
            .map_err(|e| Error::io("reading HID response", e))?;

        if resp[1] != 0x01 {
            return Err(Error::CommandFailed { command });
        }

        Ok(())
    }

    pub fn clear_all(&mut self) -> Result<()> {
        self.send(&make_packet(SUB_CLEAR_FULL), "clear_all")
    }

    pub fn toggle_all(&mut self) -> Result<()> {
        self.send(&make_packet(SUB_TOGGLE_FULL), "toggle_all")
    }

    pub fn enable_all(&mut self) -> Result<()> {
        self.send(&make_packet(SUB_ENABLE_FULL), "enable_all")
    }

    pub fn disable_all(&mut self) -> Result<()> {
        self.send(&make_packet(SUB_DISABLE_FULL), "disable_all")
    }

    pub fn clear_key(&mut self, index: u8) -> Result<()> {
        let mut pkt = make_packet(SUB_CLEAR_KEY);
        pkt[2] = index;
        self.send(&pkt, "clear_key")
    }

    pub fn toggle_key(&mut self, index: u8) -> Result<()> {
        let mut pkt = make_packet(SUB_TOGGLE_KEY);
        pkt[2] = index;
        self.send(&pkt, "toggle_key")
    }

    pub fn enable_key(&mut self, index: u8) -> Result<()> {
        let mut pkt = make_packet(SUB_ENABLE_KEY);
        pkt[2] = index;
        self.send(&pkt, "enable_key")
    }

    pub fn disable_key(&mut self, index: u8) -> Result<()> {
        let mut pkt = make_packet(SUB_DISABLE_KEY);
        pkt[2] = index;
        self.send(&pkt, "disable_key")
    }

    pub fn set_key(&mut self, index: u8, r: u8, g: u8, b: u8) -> Result<()> {
        let mut pkt = make_packet(SUB_SET_KEY);
        pkt[2] = index;
        pkt[3] = r;
        pkt[4] = g;
        pkt[5] = b;
        self.send(&pkt, "set_key")
    }
}

fn make_packet(sub: u8) -> [u8; PACKET_LEN] {
    let mut pkt = [0u8; PACKET_LEN];
    pkt[0] = CMD;
    pkt[1] = sub;
    pkt
}

/// Parse the vendor ID from a HID_ID uevent line.
/// Format: HID_ID=BBBB:VVVVVVVV:PPPPPPPP (bus:vid:pid, all hex)
fn parse_vid(line: &str) -> Option<u16> {
    let value = line.strip_prefix("HID_ID=")?;
    let vid_str = value.split(':').nth(1)?;
    // VID field is zero-padded hex (e.g. "000032AC"); from_str_radix handles leading zeros
    u32::from_str_radix(vid_str, 16).ok().and_then(|v| u16::try_from(v).ok())
}

/// Find the hidraw device path for the Framework keyboard LED interface.
fn find_device() -> Result<PathBuf> {
    let entries =
        fs::read_dir("/sys/class/hidraw").map_err(|e| Error::io("reading /sys/class/hidraw", e))?;

    for entry in entries {
        let entry = entry.map_err(|e| Error::io("reading hidraw entry", e))?;
        let name = entry.file_name();

        let device_dir = entry.path().join("device");
        let uevent_path = device_dir.join("uevent");
        if let Ok(uevent) = fs::read_to_string(&uevent_path) {
            let has_vid = uevent.lines().any(|l| parse_vid(l) == Some(VID));
            if !has_vid {
                continue;
            }
        } else {
            continue;
        }

        let rdesc_path = device_dir.join("report_descriptor");
        if let Ok(rdesc) = fs::read(&rdesc_path) {
            if contains_subslice(&rdesc, USAGE_PAGE) {
                return Ok(Path::new("/dev").join(name));
            }
        }
    }

    Err(Error::DeviceNotFound)
}

fn contains_subslice(haystack: &[u8], needle: &[u8]) -> bool {
    haystack.windows(needle.len()).any(|w| w == needle)
}
