use crate::crypto::{self, KEY_SIZE, NONCE_SIZE, SALT_SIZE};
use chrono::Utc;
use rand::Rng;
use serde::{Deserialize, Serialize};
use std::fs;
use std::io::{Read, Write};
use std::path::Path;
use zeroize::Zeroizing;

fn create_backup(path: &Path) {
    if path.exists() {
        let ts = Utc::now().format("%Y%m%d-%H%M%S");
        let mut bak = path.as_os_str().to_os_string();
        bak.push(format!(".bak.{}", ts));
        let _ = fs::copy(path, Path::new(&bak));
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Entry {
    pub id: String,
    pub name: String,
    pub password: String,
    #[serde(default)]
    pub url: String,
    #[serde(default)]
    pub notes: String,
    #[serde(default)]
    pub tags: String,
    #[serde(default)]
    pub password_history: Vec<String>,
    #[serde(default)]
    pub favorite: bool,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Vault {
    pub entries: Vec<Entry>,
}

fn generate_id() -> String {
    rand::thread_rng()
        .sample_iter(&rand::distributions::Alphanumeric)
        .take(16)
        .map(char::from)
        .collect()
}

impl Vault {
    pub fn new() -> Self {
        Vault {
            entries: Vec::new(),
        }
    }

    pub fn add_entry(&mut self, name: String, password: String, url: String, notes: String, tags: String) -> Entry {
        let now = Utc::now().to_rfc3339();
        let entry = Entry {
            id: generate_id(),
            name,
            password,
            url,
            notes,
            tags,
            password_history: Vec::new(),
            favorite: false,
            created_at: now.clone(),
            updated_at: now,
        };
        self.entries.push(entry.clone());
        entry
    }

    pub fn update_entry(&mut self, id: &str, name: String, password: String, url: String, notes: String, tags: String) -> bool {
        if let Some(entry) = self.entries.iter_mut().find(|e| e.id == id) {
            entry.name = name;
            if entry.password != password {
                entry.password_history.push(entry.password.clone());
            }
            entry.password = password;
            entry.url = url;
            entry.notes = notes;
            entry.tags = tags;
            entry.updated_at = Utc::now().to_rfc3339();
            true
        } else {
            false
        }
    }

    pub fn delete_entry(&mut self, id: &str) -> bool {
        let len = self.entries.len();
        self.entries.retain(|e| e.id != id);
        self.entries.len() < len
    }

    pub fn get_entry(&self, id: &str) -> Option<&Entry> {
        self.entries.iter().find(|e| e.id == id)
    }

    pub fn search(&self, query: &str) -> Vec<&Entry> {
        if query.is_empty() {
            self.entries.iter().collect()
        } else {
            let q = query.to_lowercase();
            self.entries
                .iter()
                .filter(|e| {
                    e.name.to_lowercase().contains(&q)
                        || e.url.to_lowercase().contains(&q)
                        || e.notes.to_lowercase().contains(&q)
                        || e.tags.to_lowercase().contains(&q)
                })
                .collect()
        }
    }

    pub fn save_to_file(
        &self,
        path: &Path,
        master_password: &str,
    ) -> Result<(Zeroizing<[u8; KEY_SIZE]>, [u8; SALT_SIZE]), String> {
        create_backup(path);
        let salt = crypto::generate_salt();
        let key: Zeroizing<[u8; KEY_SIZE]> = crypto::derive_key(master_password, &salt)?;
        let json = serde_json::to_vec(self).map_err(|e| format!("Serialization failed: {}", e))?;
        let (ciphertext, nonce) = crypto::encrypt(&key, &json)?;

        let mut file = fs::File::create(path).map_err(|e| format!("File create failed: {}", e))?;
        file.write_all(&salt)
            .map_err(|e| format!("Write salt failed: {}", e))?;
        file.write_all(&nonce)
            .map_err(|e| format!("Write nonce failed: {}", e))?;
        file.write_all(&ciphertext)
            .map_err(|e| format!("Write ciphertext failed: {}", e))?;
        Ok((key, salt))
    }

    pub fn save_with_key(
        &self,
        path: &Path,
        key: &[u8; KEY_SIZE],
        salt: &[u8; SALT_SIZE],
    ) -> Result<(), String> {
        create_backup(path);
        let json = serde_json::to_vec(self).map_err(|e| format!("Serialization failed: {}", e))?;
        let (ciphertext, nonce) = crypto::encrypt(key, &json)?;
        let mut file = fs::File::create(path).map_err(|e| format!("File create failed: {}", e))?;
        file.write_all(salt)
            .map_err(|e| format!("Write salt failed: {}", e))?;
        file.write_all(&nonce)
            .map_err(|e| format!("Write nonce failed: {}", e))?;
        file.write_all(&ciphertext)
            .map_err(|e| format!("Write ciphertext failed: {}", e))?;
        Ok(())
    }

    pub fn load_from_file(
        path: &Path,
        master_password: &str,
    ) -> Result<(Self, Zeroizing<[u8; KEY_SIZE]>, [u8; SALT_SIZE]), String> {
        let mut file = fs::File::open(path).map_err(|e| format!("File open failed: {}", e))?;

        let mut salt = [0u8; SALT_SIZE];
        file.read_exact(&mut salt)
            .map_err(|e| format!("Read salt failed: {}", e))?;

        let mut nonce = [0u8; NONCE_SIZE];
        file.read_exact(&mut nonce)
            .map_err(|e| format!("Read nonce failed: {}", e))?;

        let mut ciphertext = Vec::new();
        file.read_to_end(&mut ciphertext)
            .map_err(|e| format!("Read ciphertext failed: {}", e))?;

        let key = crypto::derive_key(master_password, &salt)?;
        let json = crypto::decrypt(&key, &ciphertext, &nonce)?;
        let vault: Vault =
            serde_json::from_slice(&json).map_err(|e| format!("Deserialization failed: {}", e))?;
        Ok((vault, key, salt))
    }

    pub fn export_csv(&self, path: &Path) -> Result<(), String> {
        let mut wtr = csv::Writer::from_path(path)
            .map_err(|e| format!("CSV create failed: {}", e))?;
        wtr.write_record(&["name", "password", "url", "notes", "tags"])
            .map_err(|e| format!("CSV write header failed: {}", e))?;
        for entry in &self.entries {
            wtr.write_record(&[&entry.name, &entry.password, &entry.url, &entry.notes, &entry.tags])
                .map_err(|e| format!("CSV write entry failed: {}", e))?;
        }
        wtr.flush().map_err(|e| format!("CSV flush failed: {}", e))?;
        Ok(())
    }

    pub fn import_csv(&mut self, path: &Path) -> Result<usize, String> {
        let mut rdr = csv::Reader::from_path(path)
            .map_err(|e| format!("CSV open failed: {}", e))?;
        let mut count = 0;
        for result in rdr.records() {
            let record = result.map_err(|e| format!("CSV read failed: {}", e))?;
            if record.len() >= 2 {
                let name = record.get(0).unwrap_or("").to_string();
                let password = record.get(1).unwrap_or("").to_string();
                let url = record.get(2).unwrap_or("").to_string();
                let notes = record.get(3).unwrap_or("").to_string();
                let tags = record.get(4).unwrap_or("").to_string();
                self.add_entry(name, password, url, notes, tags);
                count += 1;
            }
        }
        Ok(count)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    fn temp_vault_path(name: &str) -> PathBuf {
        use std::sync::atomic::{AtomicU32, Ordering};
        static COUNTER: AtomicU32 = AtomicU32::new(0);
        let mut path = std::env::temp_dir();
        path.push(format!("vaulst_test_{}_{}.dat", name, COUNTER.fetch_add(1, Ordering::SeqCst)));
        let _ = fs::remove_file(&path);
        path
    }

    #[test]
    fn test_add_and_search() {
        let mut vault = Vault::new();
        vault.add_entry("GitHub".into(), "gh_secret123".into(), "https://github.com".into(), String::new(), "dev".into());
        vault.add_entry("Gmail".into(), "gm_pass456".into(), "https://gmail.com".into(), String::new(), "personal".into());

        assert_eq!(vault.entries.len(), 2);

        let results = vault.search("git");
        assert_eq!(results.len(), 1);
        assert_eq!(results[0].name, "GitHub");

        let results = vault.search("");
        assert_eq!(results.len(), 2);
    }

    #[test]
    fn test_save_load_roundtrip() {
        let mut vault = Vault::new();
        vault.add_entry("TestSite".into(), "test_pass!".into(), String::new(), String::new(), String::new());
        vault.add_entry("AnotherSite".into(), "another_pass".into(), String::new(), String::new(), String::new());

        let path = temp_vault_path("roundtrip");
        let password = "my_secure_master_password";

        vault.save_to_file(&path, password).unwrap();
        let (loaded, _key, _salt) = Vault::load_from_file(&path, password).unwrap();

        assert_eq!(loaded.entries.len(), 2);
        assert_eq!(loaded.entries[0].name, "TestSite");
        assert_eq!(loaded.entries[0].password, "test_pass!");

        let _ = fs::remove_file(&path);
    }

    #[test]
    fn test_wrong_password_fails_to_load() {
        let mut vault = Vault::new();
        vault.add_entry("Site".into(), "pass".into(), String::new(), String::new(), String::new());

        let path = temp_vault_path("wrong_pass");
        vault.save_to_file(&path, "correct_password").unwrap();

        let result = Vault::load_from_file(&path, "wrong_password").map(|_| ());
        assert!(result.is_err());

        let _ = fs::remove_file(&path);
    }

    #[test]
    fn test_update_and_delete() {
        let mut vault = Vault::new();
        let entry = vault.add_entry("OldName".into(), "old_pass".into(), String::new(), String::new(), String::new());

        assert!(vault.update_entry(&entry.id, "NewName".into(), "new_pass".into(), String::new(), String::new(), String::new()));
        assert_eq!(vault.entries[0].name, "NewName");
        assert_eq!(vault.entries[0].password, "new_pass");

        assert!(vault.delete_entry(&entry.id));
        assert_eq!(vault.entries.len(), 0);

        assert!(!vault.delete_entry("nonexistent"));
    }
}
