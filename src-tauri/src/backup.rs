use std::fs;
use std::path::{Path, PathBuf};

use aes_gcm::aead::{Aead, KeyInit};
use aes_gcm::{Aes256Gcm, Nonce};
use pbkdf2::pbkdf2_hmac;
use rusqlite::Connection;
use sha2::Sha256;

const MAGIC: &[u8; 5] = b"OTBK1";
const SALT_LEN: usize = 16;
const NONCE_LEN: usize = 12;
const PBKDF2_ROUNDS: u32 = 100_000;
const MAX_AUTO_BACKUPS: usize = 5;

fn derive_key(password: &str, salt: &[u8]) -> [u8; 32] {
    let mut key = [0u8; 32];
    pbkdf2_hmac::<Sha256>(password.as_bytes(), salt, PBKDF2_ROUNDS, &mut key);
    key
}

pub fn encrypt_bytes(plaintext: &[u8], password: &str) -> Result<Vec<u8>, String> {
    if password.is_empty() {
        return Err("backup password cannot be empty".to_string());
    }
    let mut salt = [0u8; SALT_LEN];
    let mut nonce_bytes = [0u8; NONCE_LEN];
    getrandom::getrandom(&mut salt).map_err(|e| e.to_string())?;
    getrandom::getrandom(&mut nonce_bytes).map_err(|e| e.to_string())?;

    let key = derive_key(password, &salt);
    let cipher = Aes256Gcm::new_from_slice(&key).map_err(|e| e.to_string())?;
    let ciphertext = cipher
        .encrypt(Nonce::from_slice(&nonce_bytes), plaintext)
        .map_err(|e| format!("encryption failed: {e}"))?;

    let mut out = Vec::with_capacity(MAGIC.len() + SALT_LEN + NONCE_LEN + ciphertext.len());
    out.extend_from_slice(MAGIC);
    out.extend_from_slice(&salt);
    out.extend_from_slice(&nonce_bytes);
    out.extend_from_slice(&ciphertext);
    Ok(out)
}

pub fn decrypt_bytes(blob: &[u8], password: &str) -> Result<Vec<u8>, String> {
    let header_len = MAGIC.len() + SALT_LEN + NONCE_LEN;
    if blob.len() < header_len || &blob[..MAGIC.len()] != MAGIC {
        return Err("invalid backup file format".to_string());
    }
    let salt = &blob[MAGIC.len()..MAGIC.len() + SALT_LEN];
    let nonce_bytes = &blob[MAGIC.len() + SALT_LEN..header_len];
    let ciphertext = &blob[header_len..];

    let key = derive_key(password, salt);
    let cipher = Aes256Gcm::new_from_slice(&key).map_err(|e| e.to_string())?;
    cipher
        .decrypt(Nonce::from_slice(nonce_bytes), ciphertext)
        .map_err(|_| "decryption failed: wrong password or corrupted backup".to_string())
}

pub fn create_encrypted_backup(
    db_path: &Path,
    password: &str,
    dest_path: &Path,
) -> Result<(), String> {
    let raw = fs::read(db_path).map_err(|e| e.to_string())?;
    let encrypted = encrypt_bytes(&raw, password)?;
    if let Some(parent) = dest_path.parent() {
        fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    fs::write(dest_path, encrypted).map_err(|e| e.to_string())
}

pub fn restore_encrypted_backup(
    backup_path: &Path,
    password: &str,
    target_db_path: &Path,
) -> Result<(), String> {
    let blob = fs::read(backup_path).map_err(|e| e.to_string())?;
    let plain = decrypt_bytes(&blob, password)?;

    let tmp_path = target_db_path.with_extension("restore.tmp");
    fs::write(&tmp_path, &plain).map_err(|e| e.to_string())?;

    let check = Connection::open(&tmp_path)
        .and_then(|c| c.query_row("PRAGMA integrity_check", [], |r| r.get::<_, String>(0)));
    match check {
        Ok(res) if res.eq_ignore_ascii_case("ok") => {
            fs::rename(&tmp_path, target_db_path).map_err(|e| e.to_string())?;
            Ok(())
        }
        Ok(other) => {
            let _ = fs::remove_file(&tmp_path);
            Err(format!("backup integrity check failed: {other}"))
        }
        Err(e) => {
            let _ = fs::remove_file(&tmp_path);
            Err(format!("invalid SQLite backup: {e}"))
        }
    }
}

pub fn auto_backup_on_startup(data_dir: &Path, db_path: &Path) -> Result<Option<PathBuf>, String> {
    if !db_path.exists() {
        return Ok(None);
    }
    let backup_dir = data_dir.join("backups");
    fs::create_dir_all(&backup_dir).map_err(|e| e.to_string())?;

    let stamp = chrono::Local::now().format("%Y%m%d-%H%M%S");
    let dest = backup_dir.join(format!("opentasque-{stamp}.db"));
    fs::copy(db_path, &dest).map_err(|e| e.to_string())?;

    let mut backups: Vec<PathBuf> = fs::read_dir(&backup_dir)
        .map_err(|e| e.to_string())?
        .filter_map(|e| e.ok().map(|entry| entry.path()))
        .filter(|p| p.extension().and_then(|s| s.to_str()) == Some("db"))
        .collect();
    backups.sort();
    while backups.len() > MAX_AUTO_BACKUPS {
        let oldest = backups.remove(0);
        let _ = fs::remove_file(oldest);
    }
    Ok(Some(dest))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn aes256_roundtrip_and_wrong_password() {
        let payload = b"SQLite format 3\x00test-data";
        let encrypted = encrypt_bytes(payload, "s3cr3t-pass").unwrap();
        assert_ne!(&encrypted[..], payload);

        let decrypted = decrypt_bytes(&encrypted, "s3cr3t-pass").unwrap();
        assert_eq!(decrypted, payload);

        assert!(decrypt_bytes(&encrypted, "wrong-pass").is_err());
    }
}
