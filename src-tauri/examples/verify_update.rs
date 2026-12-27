//! Verify the detached Tauri updater signatures with the application's embedded public key.
//! This utility never executes an installer or accesses a private signing key.
use base64::{engine::general_purpose::STANDARD, Engine};
use minisign_verify::{PublicKey, Signature};
use std::{env, error::Error, fs, path::PathBuf};

fn decode(text: &str) -> Result<String, Box<dyn Error>> {
    Ok(String::from_utf8(STANDARD.decode(text.trim())?)?)
}

fn main() -> Result<(), Box<dyn Error>> {
    let config: serde_json::Value = serde_json::from_str(include_str!("../tauri.conf.json"))?;
    let key = config["plugins"]["updater"]["pubkey"]
        .as_str()
        .ok_or("Missing updater public key")?;
    let key = PublicKey::decode(&decode(key)?)?;
    let installers: Vec<_> = env::args_os().skip(1).map(PathBuf::from).collect();
    if installers.is_empty() {
        return Err("Pass one or more installers with adjacent .sig files".into());
    }

    for path in installers {
        let mut sidecar = path.as_os_str().to_owned();
        sidecar.push(".sig");
        let signature = Signature::decode(&decode(&fs::read_to_string(sidecar)?)?)?;
        key.verify(&fs::read(&path)?, &signature, true)?;
        println!("Verified {}", path.display());
    }
    Ok(())
}
