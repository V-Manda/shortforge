use crate::models::Settings;
use std::{
    fs,
    path::{Path, PathBuf},
    sync::RwLock,
};

pub struct ConfigStore {
    path: PathBuf,
    value: RwLock<Settings>,
}
impl ConfigStore {
    pub fn load(path: PathBuf) -> Result<Self, String> {
        let value = if path.exists() {
            serde_json::from_str(&fs::read_to_string(&path).map_err(|e| e.to_string())?)
                .map_err(|e| format!("invalid settings.json: {e}"))?
        } else {
            let s = Settings::default();
            write(&path, &s)?;
            s
        };
        validate(&value)?;
        Ok(Self {
            path,
            value: RwLock::new(value),
        })
    }
    pub fn get(&self) -> Result<Settings, String> {
        self.value
            .read()
            .map(|v| v.clone())
            .map_err(|_| "settings lock poisoned".into())
    }
    pub fn update(&self, s: Settings) -> Result<Settings, String> {
        validate(&s)?;
        write(&self.path, &s)?;
        *self.value.write().map_err(|_| "settings lock poisoned")? = s.clone();
        Ok(s)
    }
}
fn write(path: &Path, s: &Settings) -> Result<(), String> {
    if let Some(p) = path.parent() {
        fs::create_dir_all(p).map_err(|e| e.to_string())?;
    }
    let tmp = path.with_extension("json.tmp");
    fs::write(
        &tmp,
        serde_json::to_vec_pretty(s).map_err(|e| e.to_string())?,
    )
    .map_err(|e| e.to_string())?;
    fs::rename(tmp, path).map_err(|e| e.to_string())
}
fn validate(s: &Settings) -> Result<(), String> {
    if s.default_length <= 0 || s.max_concurrent_jobs != 1 || s.fps <= 0.0 {
        return Err("invalid settings values".into());
    }
    if s.theme != "dark" {
        return Err("V1 supports the dark theme only".into());
    }
    Ok(())
}

pub fn save_credential(name: &str, secret: &str) -> Result<(), String> {
    keyring::Entry::new("ShortForge", name)
        .map_err(|e| e.to_string())?
        .set_password(secret)
        .map_err(|e| format!("secure credential storage unavailable: {e}"))
}
pub fn credential(name: &str) -> Result<String, String> {
    let value = keyring::Entry::new("ShortForge", name)
        .map_err(|e| e.to_string())?
        .get_password()
        .map_err(|e| format!("credential unavailable: {e}"));
    validate_credential(value)
}

fn validate_credential(value: Result<String, String>) -> Result<String, String> {
    value.and_then(|secret| {
        if secret.trim().is_empty() {
            Err("credential unavailable: stored key is empty".into())
        } else {
            Ok(secret)
        }
    })
}

pub fn credential_configured(name: &str) -> bool {
    credential(name).is_ok_and(|value| !value.trim().is_empty())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn defaults_persist() {
        let t = tempfile::tempdir().unwrap();
        let c = ConfigStore::load(t.path().join("settings.json")).unwrap();
        assert_eq!(c.get().unwrap().default_length, 60);
        assert!(t.path().join("settings.json").exists());
    }

    #[test]
    fn missing_credential_is_rejected() {
        assert!(validate_credential(Err("not found".into())).is_err());
        assert!(validate_credential(Ok("  ".into())).is_err());
    }
}
