use bcrypt::Version;
use sha2::{Digest, Sha256};

use sea_orm::DbErr;

fn rfid_salt_from_env() -> Option<[u8; 16]> {
    std::env::var("RFID_HASH").ok().map(|p| {
        let mut buf = [0u8; 16];
        let bytes = p.as_bytes();
        buf[..bytes.len().min(16)].copy_from_slice(&bytes[..bytes.len().min(16)]);
        buf
    })
}
pub fn old_rfid_hash(rfid_hex: &str) -> Result<String, DbErr> {
    let rfid_bytes = hex::decode(rfid_hex).map_err(|e| DbErr::Custom(format!("rfid hex: {e}")))?;
    let salt_bytes = "rv-vakio-suola".as_bytes();
    let mut hasher = Sha256::new();
    hasher.update(salt_bytes);
    hasher.update(rfid_bytes);
    let digest = hasher.finalize();
    let hex_str = hex::encode(digest);

    let filtered = hex_str
        .chars()
        .enumerate()
        .filter(|(idx, c)| !(idx % 2 == 0 && *c == '0'))
        .map(|(_, c)| c)
        .collect();

    Ok(filtered)
}

pub fn new_rfid_hash(rfid_hex: &str) -> Result<String, DbErr> {
    let salt = rfid_salt_from_env().unwrap();
    let hash = bcrypt::hash_with_salt(rfid_hex, 11, salt)
        .map_err(|e| DbErr::Custom(format!("rfid bcrypt: {e}")))?;
    Ok(hash.format_for_version(Version::TwoB))
}
