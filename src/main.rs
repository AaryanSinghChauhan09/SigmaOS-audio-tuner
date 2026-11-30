// SPDX-License-Identifier: GPL-3.0-or-later
use std::env;
use std::path::PathBuf;

fn state_path() -> PathBuf {
    sigmaos_audio_tuner::TunerConfig::state_path()
}

fn load() -> sigmaos_audio_tuner::TunerConfig {
    let path = state_path();
    sigmaos_audio_tuner::TunerConfig::load_from(&path)
        .unwrap_or_else(|_| sigmaos_audio_tuner::TunerConfig::new())
}

fn save(cfg: &sigmaos_audio_tuner::TunerConfig) -> Result<(), Box<dyn std::error::Error>> {
    let path = state_path();
    cfg.save_to(&path).map_err(|e| e.to_string())?;
    Ok(())
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = env::args().skip(1).collect();
    if args.is_empty() {
        eprintln!("usage: sigmaos-audio-tuner <command>");
        eprintln!("commands: add list select remove get volume mute path");
        return Ok(());
    }
    match args[0].as_str() {
        "add" => {
            if args.len() < 7 {
                return Err("usage: sigmaos-audio-tuner add <id> <name> <bass> <mid> <treble> <volume> [description]".into());
            }
            let mut cfg = load();
            let mut preset = sigmaos_audio_tuner::AudioPreset::new(&args[1], &args[2])?
                .with_bass(args[3].parse()?)?
                .with_mid(args[4].parse()?)?
                .with_treble(args[5].parse()?)?
                .with_volume(args[6].parse()?)?;
            if args.len() > 7 {
                preset = preset.with_description(args[7].clone());
            }
            cfg.add_preset(preset)?;
            save(&cfg)?;
            println!("preset '{}' added", args[1]);
        }
        "list" => {
            let cfg = load();
            for preset in cfg.list_presets() {
                println!(
                    "{}: {} (bass:{}, mid:{}, treble:{}, vol:{}){}",
                    preset.id,
                    preset.name,
                    preset.bass,
                    preset.mid,
                    preset.treble,
                    preset.volume,
                    preset
                        .description
                        .as_ref()
                        .map(|d| format!(" - {}", d))
                        .unwrap_or_default()
                );
            }
        }
        "select" => {
            if args.len() != 2 {
                return Err("usage: sigmaos-audio-tuner select <id>".into());
            }
            let mut cfg = load();
            cfg.set_current_preset(&args[1])?;
            save(&cfg)?;
            println!("preset '{}' selected", args[1]);
        }
        "get" => {
            if args.len() != 2 {
                return Err("usage: sigmaos-audio-tuner get <id>".into());
            }
            let cfg = load();
            let preset = cfg.get_preset(&args[1])?;
            println!(
                "{}: {} (bass:{}, mid:{}, treble:{}, vol:{}){}",
                preset.id,
                preset.name,
                preset.bass,
                preset.mid,
                preset.treble,
                preset.volume,
                preset
                    .description
                    .as_ref()
                    .map(|d| format!(" - {}", d))
                    .unwrap_or_default()
            );
        }
        "remove" => {
            if args.len() != 2 {
                return Err("usage: sigmaos-audio-tuner remove <id>".into());
            }
            let mut cfg = load();
            cfg.remove_preset(&args[1])?;
            save(&cfg)?;
            println!("preset '{}' removed", args[1]);
        }
        "volume" => {
            if args.len() != 2 {
                return Err("usage: sigmaos-audio-tuner volume <0-100>".into());
            }
            let mut cfg = load();
            cfg.set_global_volume(args[1].parse()?)?;
            save(&cfg)?;
            println!("global volume set to {}", args[1]);
        }
        "mute" => {
            let mut cfg = load();
            let muted = cfg.toggle_mute();
            save(&cfg)?;
            println!("mute: {}", if muted { "on" } else { "off" });
        }
        "path" => println!("{}", state_path().display()),
        _ => return Err(format!("unknown command: {}", args[0]).into()),
    }
    Ok(())
}
