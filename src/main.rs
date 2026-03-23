mod cli;
mod error;
mod hid;
mod keys;

use clap::Parser;

use cli::{Cli, Command};
use error::{Error, Result};
use keys::KeyMap;

fn parse_color(s: &str) -> Result<(u8, u8, u8)> {
    match s.to_ascii_lowercase().as_str() {
        "red" => return Ok((255, 0, 0)),
        "green" => return Ok((0, 255, 0)),
        "blue" => return Ok((0, 0, 255)),
        "white" => return Ok((255, 255, 255)),
        "black" | "off" => return Ok((0, 0, 0)),
        _ => {}
    }

    // RGB decimal: 255,0,0
    if let Some((r_str, rest)) = s.split_once(',') {
        if let Some((g_str, b_str)) = rest.split_once(',') {
            if let (Ok(r), Ok(g), Ok(b)) = (r_str.parse(), g_str.parse(), b_str.parse()) {
                return Ok((r, g, b));
            }
        }
        return Err(Error::InvalidColor(s.to_string()));
    }

    // Hex: ff0000 or #ff0000
    let hex = s.strip_prefix('#').unwrap_or(s);
    if hex.len() == 6 && hex.is_ascii() {
        if let (Ok(r), Ok(g), Ok(b)) = (
            u8::from_str_radix(&hex[0..2], 16),
            u8::from_str_radix(&hex[2..4], 16),
            u8::from_str_radix(&hex[4..6], 16),
        ) {
            return Ok((r, g, b));
        }
    }

    Err(Error::InvalidColor(s.to_string()))
}

fn resolve_single(keymap: &KeyMap, s: &str) -> Result<Vec<u8>> {
    if s.is_empty() {
        return Err(Error::InvalidTarget("empty target".into()));
    }
    // Try key name first, then fall back to raw index.
    // This ensures keys named "0"-"9" are reachable by name.
    if let Some(indices) = keys::lookup(keymap, s) {
        return Ok(indices.to_vec());
    }
    if let Ok(n) = s.parse::<u8>() {
        if n > keys::MAX_INDEX {
            return Err(Error::IndexOutOfRange(n));
        }
        return Ok(vec![n]);
    }
    Err(Error::UnknownKey(s.to_string()))
}

fn parse_target(keymap: &KeyMap, s: &str) -> Result<Vec<u8>> {
    let s = s.to_ascii_lowercase();

    if s.is_empty() {
        return Err(Error::InvalidTarget("empty target".into()));
    }

    if s == "all" {
        return Ok((0..=keys::MAX_INDEX).collect());
    }

    // Inclusive index range: 0..=13
    if let Some((start, end)) = s.split_once("..=") {
        let start: u8 = start
            .parse()
            .map_err(|_| Error::InvalidTarget(s.clone()))?;
        let end: u8 = end.parse().map_err(|_| Error::InvalidTarget(s.clone()))?;
        if start > keys::MAX_INDEX || end > keys::MAX_INDEX {
            return Err(Error::InvalidTarget(s));
        }
        if start > end {
            return Err(Error::InvalidTarget(format!("{s} (start > end)")));
        }
        return Ok((start..=end).collect());
    }

    // Exclusive index range: 0..13
    if let Some((start, end)) = s.split_once("..") {
        let start: u8 = start
            .parse()
            .map_err(|_| Error::InvalidTarget(s.clone()))?;
        let end: u8 = end.parse().map_err(|_| Error::InvalidTarget(s.clone()))?;
        if end == 0 || start > keys::MAX_INDEX || end - 1 > keys::MAX_INDEX {
            return Err(Error::InvalidTarget(s));
        }
        if start >= end {
            return Err(Error::InvalidTarget(format!("{s} (start >= end)")));
        }
        return Ok((start..end).collect());
    }

    // Key name range: only for single-char names (a-z, 0-9)
    if let Some((start, end)) = s.split_once('-') {
        if start.len() == 1 && end.len() == 1 {
            let start_byte = start.as_bytes()[0];
            let end_byte = end.as_bytes()[0];
            if keys::lookup(keymap, start).is_some() && keys::lookup(keymap, end).is_some() {
                if start_byte > end_byte {
                    return Err(Error::InvalidTarget(format!("{s} (start > end)")));
                }
                let mut indices = Vec::new();
                for c in start_byte..=end_byte {
                    let name = String::from(c as char);
                    if let Some(idxs) = keys::lookup(keymap, &name) {
                        indices.extend(idxs);
                    }
                }
                if !indices.is_empty() {
                    return Ok(indices);
                }
            }
        }
    }

    resolve_single(keymap, &s)
}

fn run() -> Result<()> {
    let cli = Cli::parse();

    match cli.command {
        Command::List => {
            let (keymap, _) = keys::load()?;
            keys::print_table(&keymap);
        }
        Command::Set { target, color } => {
            let keymap = keys::load_keymap()?;
            let mut dev = hid::Device::find_and_open()?;
            let (r, g, b) = parse_color(&color)?;
            for idx in parse_target(&keymap, &target)? {
                dev.set_key(idx, r, g, b)?;
            }
        }
        Command::Clear { target } => {
            let mut dev = hid::Device::find_and_open()?;
            match target {
                None => dev.clear_all()?,
                Some(t) => {
                    let keymap = keys::load_keymap()?;
                    for idx in parse_target(&keymap, &t)? {
                        dev.clear_key(idx)?;
                    }
                }
            }
        }
        Command::Toggle { target } => {
            let mut dev = hid::Device::find_and_open()?;
            match target {
                None => dev.toggle_all()?,
                Some(t) => {
                    let keymap = keys::load_keymap()?;
                    for idx in parse_target(&keymap, &t)? {
                        dev.toggle_key(idx)?;
                    }
                }
            }
        }
        Command::Enable { target } => {
            let mut dev = hid::Device::find_and_open()?;
            match target {
                None => dev.enable_all()?,
                Some(t) => {
                    let keymap = keys::load_keymap()?;
                    for idx in parse_target(&keymap, &t)? {
                        dev.enable_key(idx)?;
                    }
                }
            }
        }
        Command::Disable { target } => {
            let mut dev = hid::Device::find_and_open()?;
            match target {
                None => dev.disable_all()?,
                Some(t) => {
                    let keymap = keys::load_keymap()?;
                    for idx in parse_target(&keymap, &t)? {
                        dev.disable_key(idx)?;
                    }
                }
            }
        }
    }

    Ok(())
}

fn main() {
    if let Err(e) = run() {
        eprintln!("error: {e}");
        std::process::exit(1);
    }
}
