use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::{Path, PathBuf};

/// Persistent store for user-defined custom device labels/aliases.
#[derive(Debug, Clone)]
pub struct AliasStore {
    path: PathBuf,
    aliases: HashMap<String, String>,
}

impl AliasStore {
    pub fn default_path() -> PathBuf {
        let base = dirs::config_dir().unwrap_or_else(|| PathBuf::from("."));
        base.join("TraceHID").join("aliases.json")
    }

    pub fn load_default() -> Self {
        Self::with_path(Self::default_path())
    }

    pub fn with_path(path: PathBuf) -> Self {
        let aliases = fs::read_to_string(&path)
            .ok()
            .and_then(|contents| serde_json::from_str::<HashMap<String, String>>(&contents).ok())
            .unwrap_or_default();
        Self { path, aliases }
    }

    pub fn in_memory_empty() -> Self {
        Self {
            path: PathBuf::from("aliases.json"),
            aliases: HashMap::new(),
        }
    }

    pub fn path(&self) -> &Path {
        &self.path
    }

    pub fn get(&self, hardware_key: &str) -> Option<&str> {
        self.aliases.get(hardware_key).map(String::as_str)
    }

    pub fn set(&mut self, hardware_key: &str, alias: Option<String>) -> std::io::Result<()> {
        let cleaned = alias
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty());

        match cleaned {
            Some(label) => {
                self.aliases.insert(hardware_key.to_string(), label);
            }
            None => {
                self.aliases.remove(hardware_key);
            }
        }
        self.save()
    }

    pub fn save(&self) -> std::io::Result<()> {
        if let Some(parent) = self.path.parent() {
            if !parent.as_os_str().is_empty() {
                fs::create_dir_all(parent)?;
            }
        }
        let json = serde_json::to_string_pretty(&self.aliases)
            .map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidData, e))?;
        fs::write(&self.path, json)
    }
}

/// Persistent store for user-hidden device hardware keys.
#[derive(Debug, Clone)]
pub struct HiddenStore {
    path: PathBuf,
    hidden: HashSet<String>,
}

impl HiddenStore {
    pub fn default_path() -> PathBuf {
        let base = dirs::config_dir().unwrap_or_else(|| PathBuf::from("."));
        base.join("TraceHID").join("hidden.json")
    }

    pub fn load_default() -> Self {
        Self::with_path(Self::default_path())
    }

    pub fn with_path(path: PathBuf) -> Self {
        let hidden = fs::read_to_string(&path)
            .ok()
            .and_then(|contents| serde_json::from_str::<HashSet<String>>(&contents).ok())
            .unwrap_or_default();
        Self { path, hidden }
    }

    pub fn is_hidden(&self, hardware_key: &str) -> bool {
        self.hidden.contains(hardware_key)
    }

    pub fn set_hidden(&mut self, hardware_key: &str, hidden: bool) -> std::io::Result<()> {
        if hidden {
            self.hidden.insert(hardware_key.to_string());
        } else {
            self.hidden.remove(hardware_key);
        }
        self.save()
    }

    pub fn save(&self) -> std::io::Result<()> {
        if let Some(parent) = self.path.parent() {
            if !parent.as_os_str().is_empty() {
                fs::create_dir_all(parent)?;
            }
        }
        let mut sorted: Vec<&String> = self.hidden.iter().collect();
        sorted.sort();
        let json = serde_json::to_string_pretty(&sorted)
            .map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidData, e))?;
        fs::write(&self.path, json)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    #[test]
    fn alias_roundtrip_save_load_delete() {
        let dir = tempdir().unwrap();
        let file = dir.path().join("TraceHID").join("aliases.json");

        {
            let mut store = AliasStore::with_path(file.clone());
            store
                .set("231D:0126:SN001", Some("  Right Stick  ".into()))
                .unwrap();
            assert_eq!(store.get("231D:0126:SN001"), Some("Right Stick"));
        }

        let reloaded = AliasStore::with_path(file.clone());
        assert_eq!(reloaded.get("231D:0126:SN001"), Some("Right Stick"));

        let mut store = reloaded;
        store.set("231D:0126:SN001", Some("   ".into())).unwrap();
        assert_eq!(store.get("231D:0126:SN001"), None);

        let reloaded_after_clear = AliasStore::with_path(file);
        assert_eq!(reloaded_after_clear.get("231D:0126:SN001"), None);
    }

    #[test]
    fn hidden_roundtrip_save_load_unhide() {
        let dir = tempdir().unwrap();
        let file = dir.path().join("TraceHID").join("hidden.json");

        {
            let mut store = HiddenStore::with_path(file.clone());
            assert!(!store.is_hidden("0000:0000:ABC"));
            store.set_hidden("0000:0000:ABC", true).unwrap();
            assert!(store.is_hidden("0000:0000:ABC"));
        }

        let mut reloaded = HiddenStore::with_path(file.clone());
        assert!(reloaded.is_hidden("0000:0000:ABC"));
        reloaded.set_hidden("0000:0000:ABC", false).unwrap();

        let reloaded2 = HiddenStore::with_path(file);
        assert!(!reloaded2.is_hidden("0000:0000:ABC"));
    }
}
