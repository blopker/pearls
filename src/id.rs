use chrono::{DateTime, Utc};
use sha2::{Digest, Sha256};
use uuid::Uuid;

/// Generate a unique issue ID in the format "pl-{6-hex-chars}"
///
/// Uses SHA256 hash of: title + timestamp + random UUID
/// This ensures collision resistance while keeping IDs short and readable.
pub fn generate_id(title: &str, timestamp: &DateTime<Utc>) -> String {
    let mut hasher = Sha256::new();
    hasher.update(title.as_bytes());
    hasher.update(timestamp.to_rfc3339().as_bytes());
    hasher.update(Uuid::new_v4().as_bytes());
    let hash = hasher.finalize();
    format!("pl-{}", hex::encode(&hash[..3])) // 6 hex chars
}

/// Validate that a string is a valid issue ID format
pub fn is_valid_id(id: &str) -> bool {
    if !id.starts_with("pl-") {
        return false;
    }
    let hex_part = &id[3..];
    hex_part.len() == 6 && hex_part.chars().all(|c| c.is_ascii_hexdigit())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_generate_id_format() {
        let id = generate_id("Test issue", &Utc::now());
        assert!(id.starts_with("pl-"));
        assert_eq!(id.len(), 9); // "pl-" + 6 hex chars
    }

    #[test]
    fn test_generate_id_uniqueness() {
        let now = Utc::now();
        let id1 = generate_id("Test", &now);
        let id2 = generate_id("Test", &now);
        // Should be different due to UUID randomness
        assert_ne!(id1, id2);
    }

    #[test]
    fn test_is_valid_id() {
        assert!(is_valid_id("pl-a3f2dd"));
        assert!(is_valid_id("pl-000000"));
        assert!(is_valid_id("pl-ffffff"));
        assert!(is_valid_id("pl-ABCDEF"));

        assert!(!is_valid_id("pl-abc")); // too short
        assert!(!is_valid_id("pl-abcdefg")); // too long
        assert!(!is_valid_id("xx-abcdef")); // wrong prefix
        assert!(!is_valid_id("pl-ghijkl")); // invalid hex
        assert!(!is_valid_id("")); // empty
    }
}
