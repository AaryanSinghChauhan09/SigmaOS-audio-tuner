use std::env; use std::fs; use std::path::PathBuf;
fn state_path() -> PathBuf { dirs::state_dir().map(|p| p.join("sigmaos/audio-tuner.json")).unwrap_or_else(|| PathBuf::from("/var/lib/sigmaos/audio-tuner.json")) }
fn load() -> sigmaos_audio_tuner::TunerConfig {
    let path = state_path();
    if path.exists() { sigmaos_audio_tuner::TunerConfig::from_json(&fs::read_to_string(&path).unwrap()).unwrap_or_else(|_| sigmaos_audio_tuner::TunerConfig::new()) }
    else { sigmaos_audio_tuner::TunerConfig::new() }
}
fn save(cfg: &sigmaos_audio_tuner::TunerConfig) -> Result<(), Box<dyn std::error::Error>> {
    let path = state_path();
    if let Some(parent) = path.parent() { fs::create_dir_all(parent)?; }
    fs::write(&path, cfg.to_json()?)?;
    Ok(())
}
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = env::args().skip(1).collect();
    if args.is_empty() { eprintln!("usage: sigmaos-audio-tuner <command>\ncommands: add list select remove path"); return Ok(()); }
    match args[0].as_str() {
        "add" => {
            if args.len() < 6 { return Err("usage: sigmaos-audio-tuner add <id> <name> <bass> <treble> <volume>".into()); }
            let mut cfg = load();
            cfg.add_preset(sigmaos_audio_tuner::AudioPreset { id: args[1].clone(), name: args[2].clone(), bass: args[3].parse()?, treble: args[4].parse()?, volume: args[5].parse()? })?;
            save(&cfg)?;
            println!("preset '{}' added", args[1]);
        }
        "list" => { for preset in load().list_presets() { println!("{}: {} (bass:{}, treble:{}, vol:{})", preset.id, preset.name, preset.bass, preset.treble, preset.volume); } }
        "select" => {
            if args.len() != 2 { return Err("usage: sigmaos-audio-tuner select <id>".into()); }
            let mut cfg = load();
            cfg.current_preset = args[1].clone();
            save(&cfg)?;
            println!("preset '{}' selected", args[1]);
        }
        "remove" => {
            if args.len() != 2 { return Err("usage: sigmaos-audio-tuner remove <id>".into()); }
            let mut cfg = load();
            cfg.presets.remove(&args[1]);
            save(&cfg)?;
            println!("preset '{}' removed", args[1]);
        }
        "path" => println!("{}", state_path().display()),
        _ => return Err(format!("unknown command: {}", args[0]).into()),
    }
    Ok(())
}
