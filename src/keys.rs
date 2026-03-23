use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::{Path, PathBuf};

use serde::Deserialize;

use crate::error::{Error, Result};

pub const MAX_INDEX: u8 = 96;

pub type KeyMap = HashMap<String, Vec<u8>>;

#[derive(Deserialize)]
struct Config {
    keys: Vec<KeyEntry>,
    layout: Option<Vec<Vec<Vec<String>>>>,
}

#[derive(Deserialize)]
struct KeyEntry {
    names: Vec<String>,
    leds: Vec<u8>,
}

fn config_path() -> Result<PathBuf> {
    let config_dir = std::env::var("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .or_else(|_| std::env::var("HOME").map(|h| PathBuf::from(h).join(".config")))
        .map_err(|_| Error::ConfigParse("neither XDG_CONFIG_HOME nor HOME is set".into()))?;
    Ok(config_dir.join("kb_led").join("keys.toml"))
}

fn read_config(path: &Path) -> Result<Config> {
    let content = fs::read_to_string(path).map_err(|e| {
        Error::io(
            format!(
                "reading {}\n  Create this file with key mappings, e.g.:\n    [[keys]]\n    names = [\"esc\", \"escape\"]\n    leds = [7]",
                path.display()
            ),
            e,
        )
    })?;

    toml::from_str(&content)
        .map_err(|e| Error::ConfigParse(format!("parsing {}: {e}", path.display())))
}

fn build_keymap(config: &Config) -> Result<(KeyMap, HashSet<String>)> {
    let mut map = KeyMap::new();
    let mut canonical_names = HashSet::new();

    for entry in &config.keys {
        if entry.names.is_empty() || entry.leds.is_empty() {
            return Err(Error::ConfigEmptyEntry);
        }
        for &idx in &entry.leds {
            if idx > MAX_INDEX {
                return Err(Error::ConfigIndexOutOfRange(idx));
            }
        }
        let canonical = entry.names[0].to_ascii_lowercase();
        canonical_names.insert(canonical);
        for name in &entry.names {
            if name.is_empty() {
                return Err(Error::ConfigEmptyEntry);
            }
            let lower = name.to_ascii_lowercase();
            if map.contains_key(&lower) {
                return Err(Error::ConfigDuplicateKey(name.clone()));
            }
            map.insert(lower, entry.leds.clone());
        }
    }

    Ok((map, canonical_names))
}

fn validate_layout(
    layout: &[Vec<Vec<String>>],
    map: &KeyMap,
    canonical_names: &HashSet<String>,
) -> Result<()> {
    // Track seen keys by their LED indices (physical identity),
    // so aliases for the same key are detected as duplicates.
    let mut seen_leds: HashSet<Vec<u8>> = HashSet::new();
    let mut covered_canonicals = HashSet::new();

    for row in layout {
        for slot in row {
            for name in slot {
                let lower = name.to_ascii_lowercase();
                let leds = map
                    .get(&lower)
                    .ok_or_else(|| Error::LayoutUnknownKey(name.clone()))?;
                if !seen_leds.insert(leds.clone()) {
                    return Err(Error::LayoutDuplicateKey(name.clone()));
                }
                // Mark the canonical name for this key as covered
                if canonical_names.contains(&lower) {
                    covered_canonicals.insert(lower);
                } else {
                    // Alias used — find its canonical by matching leds
                    for canonical in canonical_names {
                        if map.get(canonical) == Some(leds) {
                            covered_canonicals.insert(canonical.clone());
                        }
                    }
                }
            }
        }
    }

    for canonical in canonical_names {
        if !covered_canonicals.contains(canonical) {
            return Err(Error::LayoutMissingKey(canonical.clone()));
        }
    }

    Ok(())
}

/// Load only the key map (skips layout validation).
pub fn load_keymap() -> Result<KeyMap> {
    let path = config_path()?;
    let config = read_config(&path)?;
    let (map, _) = build_keymap(&config)?;
    Ok(map)
}

/// Load key map and validate layout.
pub fn load() -> Result<(KeyMap, Vec<Vec<Vec<String>>>)> {
    let path = config_path()?;
    let config = read_config(&path)?;
    let (map, canonical_names) = build_keymap(&config)?;

    let layout = config.layout.unwrap_or_default();
    if !layout.is_empty() {
        validate_layout(&layout, &map, &canonical_names)?;
    }

    Ok((map, layout))
}

pub fn lookup<'a>(keys: &'a KeyMap, name: &str) -> Option<&'a [u8]> {
    keys.get(&name.to_ascii_lowercase()).map(|v| v.as_slice())
}

pub fn print_table(keys: &KeyMap) {
    let mut by_indices: HashMap<&[u8], Vec<&str>> = HashMap::new();
    for (name, indices) in keys {
        by_indices.entry(indices.as_slice()).or_default().push(name);
    }

    let mut entries: Vec<_> = by_indices.into_iter().collect();
    entries.sort_by_key(|(indices, _)| indices[0]);

    for (indices, mut names) in entries {
        names.sort();
        let idx_str: Vec<String> = indices.iter().map(|i| i.to_string()).collect();
        println!("{:>3}  {}", idx_str.join(","), names.join(", "));
    }
}
