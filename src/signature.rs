//! HMAC-SHA512 signature generation for Solidgate API requests

use base64::{engine::general_purpose, Engine as _};
use hmac::{Hmac, Mac};
use sha2::Sha512;

type HmacSha512 = Hmac<Sha512>;

/// Generate HMAC-SHA512 signature for Solidgate API request
///
/// The signature is generated as follows:
/// 1. Create payload: merchant_id + data + merchant_id
/// 2. Compute HMAC-SHA512 with private_key
/// 3. Encode result as hex string
/// 4. Encode hex string as base64
///
/// # Arguments
///
/// * `merchant_id` - Merchant ID
/// * `private_key` - Private key for HMAC
/// * `data` - Request body data (empty for GET requests)
///
/// # Example
///
/// ```
/// use solidgate_mcp::signature::generate_signature;
///
/// let signature = generate_signature("merchant123", "secret_key", b"request_body");
/// assert!(!signature.is_empty());
/// ```
pub fn generate_signature(merchant_id: &str, private_key: &str, data: &[u8]) -> String {
    // Create payload: merchant_id + data + merchant_id
    let mut payload = Vec::new();
    payload.extend_from_slice(merchant_id.as_bytes());
    payload.extend_from_slice(data);
    payload.extend_from_slice(merchant_id.as_bytes());

    // Create HMAC-SHA512
    let mut mac =
        HmacSha512::new_from_slice(private_key.as_bytes()).expect("HMAC can take key of any size");
    mac.update(&payload);
    let result = mac.finalize();
    let code_bytes = result.into_bytes();

    // Convert to hex string
    let hex_string = hex::encode(code_bytes);

    // Encode hex string as base64
    general_purpose::STANDARD.encode(hex_string.as_bytes())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_generate_signature_empty_data() {
        let sig = generate_signature("merchant", "key", b"");
        assert!(!sig.is_empty());
        // Signature should be base64 encoded
        assert!(general_purpose::STANDARD.decode(&sig).is_ok());
    }

    #[test]
    fn test_generate_signature_with_data() {
        let sig = generate_signature("merchant", "key", b"test_data");
        assert!(!sig.is_empty());
        assert!(general_purpose::STANDARD.decode(&sig).is_ok());
    }

    #[test]
    fn test_generate_signature_deterministic() {
        let sig1 = generate_signature("merchant", "key", b"data");
        let sig2 = generate_signature("merchant", "key", b"data");
        assert_eq!(sig1, sig2);
    }

    #[test]
    fn test_generate_signature_different_inputs() {
        let sig1 = generate_signature("merchant1", "key", b"data");
        let sig2 = generate_signature("merchant2", "key", b"data");
        assert_ne!(sig1, sig2);

        let sig3 = generate_signature("merchant", "key1", b"data");
        let sig4 = generate_signature("merchant", "key2", b"data");
        assert_ne!(sig3, sig4);

        let sig5 = generate_signature("merchant", "key", b"data1");
        let sig6 = generate_signature("merchant", "key", b"data2");
        assert_ne!(sig5, sig6);
    }
}
