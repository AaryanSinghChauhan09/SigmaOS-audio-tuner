// SPDX-License-Identifier: GPL-3.0-or-later
//! SigmaOS audio tuner - audio equalizer and preset management.
#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::fmt;
use std::path::PathBuf;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TunerError {
    EmptyName,
    EmptyId,
    InvalidBass(i32),
    InvalidTreble(i32),
    InvalidVolume(i32),
    InvalidMid(i32),
    NotFound(String),
    Duplicate(String),
}

impl fmt::Display for TunerError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::EmptyName => write!(f, "preset name must not be empty"),
            Self::EmptyId => write!(f, "preset id must not be empty"),
            Self::InvalidBass(v) => write!(f, "bass value {v} out of range (0-100)"),
            Self::InvalidTreble(v) => write!(f, "treble value {v} out of range (0-100)"),
            Self::InvalidVolume(v) => write!(f, "volume value {v} out of range (0-100)"),
            Self::InvalidMid(v) => write!(f, "mid value {v} out of range (0-100)"),
            Self::NotFound(id) => write!(f, "preset not found: {id}"),
            Self::Duplicate(id) => write!(f, "duplicate preset id: {id}"),
        }
    }
}

impl std::error::Error for TunerError {}

/// Audio equalizer preset with 3-band EQ and volume.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AudioPreset {
    pub id: String,
    pub name: String,
    pub bass: i32,   // 0-100
    pub mid: i32,    // 0-100
    pub treble: i32, // 0-100
    pub volume: i32, // 0-100
    pub description: Option<String>,
}

impl AudioPreset {
    pub fn new(id: impl Into<String>, name: impl Into<String>) -> Result<Self, TunerError> {
        let id = id.into();
        let name = name.into();
        if id.is_empty() {
            return Err(TunerError::EmptyId);
        }
        if name.is_empty() {
            return Err(TunerError::EmptyName);
        }
        Ok(Self {
            id,
            name,
            bass: 50,
            mid: 50,
            treble: 50,
            volume: 80,
            description: None,
        })
    }

    pub fn with_bass(mut self, bass: i32) -> Result<Self, TunerError> {
        if !(0..=100).contains(&bass) {
            return Err(TunerError::InvalidBass(bass));
        }
        self.bass = bass;
        Ok(self)
    }

    pub fn with_mid(mut self, mid: i32) -> Result<Self, TunerError> {
        if !(0..=100).contains(&mid) {
            return Err(TunerError::InvalidMid(mid));
        }
        self.mid = mid;
        Ok(self)
    }

    pub fn with_treble(mut self, treble: i32) -> Result<Self, TunerError> {
        if !(0..=100).contains(&treble) {
            return Err(TunerError::InvalidTreble(treble));
        }
        self.treble = treble;
        Ok(self)
    }

    pub fn with_volume(mut self, volume: i32) -> Result<Self, TunerError> {
        if !(0..=100).contains(&volume) {
            return Err(TunerError::InvalidVolume(volume));
        }
        self.volume = volume;
        Ok(self)
    }

    pub fn with_description(mut self, desc: impl Into<String>) -> Self {
        self.description = Some(desc.into());
        self
    }
}

/// Audio tuner configuration with preset management.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TunerConfig {
    pub current_preset: String,
    pub presets: BTreeMap<String, AudioPreset>,
    pub global_volume: i32,
    pub mute: bool,
}

impl TunerConfig {
    pub fn new() -> Self {
        Self {
            current_preset: "default".to_string(),
            presets: BTreeMap::new(),
            global_volume: 80,
            mute: false,
        }
    }

    pub fn add_preset(&mut self, preset: AudioPreset) -> Result<(), TunerError> {
        if self.presets.contains_key(&preset.id) {
            return Err(TunerError::Duplicate(preset.id));
        }
        self.presets.insert(preset.id.clone(), preset);
        Ok(())
    }

    pub fn remove_preset(&mut self, id: &str) -> Result<AudioPreset, TunerError> {
        self.presets
            .remove(id)
            .ok_or_else(|| TunerError::NotFound(id.to_string()))
    }

    pub fn get_preset(&self, id: &str) -> Result<&AudioPreset, TunerError> {
        self.presets
            .get(id)
            .ok_or_else(|| TunerError::NotFound(id.to_string()))
    }

    pub fn set_current_preset(&mut self, id: &str) -> Result<(), TunerError> {
        if !self.presets.contains_key(id) {
            return Err(TunerError::NotFound(id.to_string()));
        }
        self.current_preset = id.to_string();
        Ok(())
    }

    pub fn current_preset(&self) -> Option<&AudioPreset> {
        self.presets.get(&self.current_preset)
    }

    pub fn list_presets(&self) -> Vec<&AudioPreset> {
        self.presets.values().collect()
    }

    pub fn set_global_volume(&mut self, volume: i32) -> Result<(), TunerError> {
        if !(0..=100).contains(&volume) {
            return Err(TunerError::InvalidVolume(volume));
        }
        self.global_volume = volume;
        Ok(())
    }

    pub fn toggle_mute(&mut self) -> bool {
        self.mute = !self.mute;
        self.mute
    }

    pub fn state_path() -> PathBuf {
        if let Ok(p) = std::env::var("SIGMAOS_AUDIO_TUNER_FILE") {
            return PathBuf::from(p);
        }
        let base = std::env::var("XDG_STATE_HOME")
            .map(PathBuf::from)
            .unwrap_or_else(|_| {
                let mut p = std::env::var("HOME")
                    .map(PathBuf::from)
                    .unwrap_or_else(|_| PathBuf::from("/tmp"));
                p.push(".local/state");
                p
            });
        base.join("sigmaos/audio-tuner.json")
    }

    pub fn save_to(&self, path: &PathBuf) -> Result<(), String> {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
        }
        let json = serde_json::to_string_pretty(self).map_err(|e| e.to_string())?;
        // Atomic write via sibling temp file + rename; owner-only mode —
        // audio state must not be world-writable state.
        let mut tmp = path.clone().into_os_string();
        tmp.push(".tmp");
        let tmp = PathBuf::from(tmp);
        std::fs::write(&tmp, json).map_err(|e| e.to_string())?;
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            std::fs::set_permissions(&tmp, std::fs::Permissions::from_mode(0o600))
                .map_err(|e| e.to_string())?;
        }
        std::fs::rename(&tmp, path).map_err(|e| e.to_string())
    }

    pub fn load_from(path: &PathBuf) -> Result<Self, String> {
        if !path.exists() {
            return Ok(Self::new());
        }
        let json = std::fs::read_to_string(path).map_err(|e| e.to_string())?;
        serde_json::from_str(&json).map_err(|e| e.to_string())
    }

    pub fn to_json(&self) -> Result<String, serde_json::Error> {
        serde_json::to_string_pretty(self)
    }

    pub fn from_json(s: &str) -> Result<Self, serde_json::Error> {
        serde_json::from_str(s)
    }
}

impl Default for TunerConfig {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_create_preset() {
        let preset = AudioPreset::new("test", "Test Preset").unwrap();
        assert_eq!(preset.id, "test");
        assert_eq!(preset.name, "Test Preset");
        assert_eq!(preset.bass, 50);
        assert_eq!(preset.mid, 50);
        assert_eq!(preset.treble, 50);
        assert_eq!(preset.volume, 80);
    }

    #[test]
    fn test_preset_validation() {
        assert!(AudioPreset::new("", "name").is_err());
        assert!(AudioPreset::new("id", "").is_err());
        assert!(AudioPreset::new("id", "name")
            .unwrap()
            .with_bass(150)
            .is_err());
        assert!(AudioPreset::new("id", "name")
            .unwrap()
            .with_treble(-1)
            .is_err());
    }

    #[test]
    fn test_add_preset() {
        let mut cfg = TunerConfig::new();
        let preset = AudioPreset::new("1", "Music")
            .unwrap()
            .with_bass(70)
            .unwrap()
            .with_treble(60)
            .unwrap();
        cfg.add_preset(preset).unwrap();
        assert_eq!(cfg.list_presets().len(), 1);
    }

    #[test]
    fn test_duplicate_rejected() {
        let mut cfg = TunerConfig::new();
        let preset = AudioPreset::new("1", "Music").unwrap();
        cfg.add_preset(preset.clone()).unwrap();
        assert!(cfg.add_preset(preset).is_err());
    }

    #[test]
    fn test_set_current_preset() {
        let mut cfg = TunerConfig::new();
        let preset = AudioPreset::new("1", "Music").unwrap();
        cfg.add_preset(preset).unwrap();
        cfg.set_current_preset("1").unwrap();
        assert_eq!(cfg.current_preset, "1");
        assert!(cfg.current_preset().is_some());
    }

    #[test]
    fn test_global_volume() {
        let mut cfg = TunerConfig::new();
        cfg.set_global_volume(90).unwrap();
        assert_eq!(cfg.global_volume, 90);
        assert!(cfg.set_global_volume(150).is_err());
    }

    #[test]
    fn test_mute_toggle() {
        let mut cfg = TunerConfig::new();
        assert!(!cfg.mute);
        assert!(cfg.toggle_mute());
        assert!(cfg.mute);
        assert!(!cfg.toggle_mute());
    }

    #[test]
    fn test_persistence() {
        let mut cfg = TunerConfig::new();
        let preset = AudioPreset::new("1", "Music")
            .unwrap()
            .with_bass(70)
            .unwrap()
            .with_treble(60)
            .unwrap();
        cfg.add_preset(preset).unwrap();
        cfg.set_current_preset("1").unwrap();

        let path = PathBuf::from("/tmp/test-audio-tuner.json");
        cfg.save_to(&path).unwrap();
        let cfg2 = TunerConfig::load_from(&path).unwrap();
        assert_eq!(cfg2.list_presets().len(), 1);
        assert_eq!(cfg2.current_preset, "1");
        std::fs::remove_file(path).ok();
    }

    #[test]
    fn test_remove_preset() {
        let mut cfg = TunerConfig::new();
        let preset = AudioPreset::new("1", "Music").unwrap();
        cfg.add_preset(preset).unwrap();
        cfg.remove_preset("1").unwrap();
        assert_eq!(cfg.list_presets().len(), 0);
    }
}
