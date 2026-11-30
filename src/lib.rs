//! SigmaOS audio tuner.

#![forbid(unsafe_code)]

use std::collections::BTreeMap;
use std::fmt;

#[derive(Debug)]
pub enum TunerError { InvalidPreset(String), }
impl fmt::Display for TunerError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self { Self::InvalidPreset(e) => write!(f, "invalid preset: {e}"), }
    }
}
impl std::error::Error for TunerError {}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct AudioPreset { pub id: String, pub name: String, pub bass: i32, pub treble: i32, pub volume: i32 }

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct TunerConfig { pub current_preset: String, pub presets: BTreeMap<String, AudioPreset> }

impl TunerConfig {
    pub fn new() -> Self { Self { current_preset: "default".to_string(), presets: BTreeMap::new() } }
    pub fn add_preset(&mut self, preset: AudioPreset) -> Result<(), TunerError> {
        if preset.name.is_empty() { return Err(TunerError::InvalidPreset("name empty".into())); }
        self.presets.insert(preset.id.clone(), preset);
        Ok(())
    }
    pub fn list_presets(&self) -> Vec<&AudioPreset> { self.presets.values().collect() }
    pub fn to_json(&self) -> Result<String, serde_json::Error> { serde_json::to_string_pretty(self) }
    pub fn from_json(s: &str) -> Result<Self, serde_json::Error> { serde_json::from_str(s) }
}

#[cfg(test)]
mod tests { use super::*; #[test] fn test_add_preset() { let mut cfg = TunerConfig::new(); cfg.add_preset(AudioPreset { id: "1".to_string(), name: "Music".to_string(), bass: 50, treble: 50, volume: 80 }).unwrap(); assert_eq!(cfg.list_presets().len(), 1); } }
