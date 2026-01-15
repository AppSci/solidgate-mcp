//! AES-256-CBC encryption for Solidgate payment intents

use aes::Aes256;
use cbc::{
    cipher::{block_padding::Pkcs7, BlockDecryptMut, BlockEncryptMut, KeyIvInit},
    Decryptor, Encryptor,
};
use rand::Rng;

use crate::error::{Result, SolidgateError};

type Aes256CbcEnc = Encryptor<Aes256>;
type Aes256CbcDec = Decryptor<Aes256>;

const AES_BLOCK_SIZE: usize = 16;

/// Encrypt data using AES-256-CBC with PKCS7 padding
///
/// The encrypted data format is: IV (16 bytes) + ciphertext
///
/// # Arguments
///
/// * `key` - 32-byte encryption key (AES-256)
/// * `data` - Data to encrypt
///
/// # Returns
///
/// Encrypted data with IV prepended
///
/// # Example
///
/// ```
/// use solidgate_mcp::encryption::encrypt_cbc;
///
/// let key = &[0u8; 32]; // 32-byte key for AES-256
/// let data = b"sensitive payment data";
/// let encrypted = encrypt_cbc(key, data).unwrap();
/// assert!(encrypted.len() > data.len());
/// ```
pub fn encrypt_cbc(key: &[u8], data: &[u8]) -> Result<Vec<u8>> {
    if key.len() != 32 {
        return Err(SolidgateError::EncryptionError(format!(
            "Key must be 32 bytes for AES-256, got {}",
            key.len()
        )));
    }

    if data.is_empty() {
        return Err(SolidgateError::EncryptionError(
            "Cannot encrypt empty data".to_string(),
        ));
    }

    // Generate random IV
    let mut iv = [0u8; AES_BLOCK_SIZE];
    rand::rng().fill(&mut iv);

    // Create encryptor
    let cipher = Aes256CbcEnc::new(key.into(), &iv.into());

    // Calculate padded length
    let padded_len = data.len() + (AES_BLOCK_SIZE - (data.len() % AES_BLOCK_SIZE));

    // Create buffer with IV + padded data
    let mut result = vec![0u8; AES_BLOCK_SIZE + padded_len];
    result[..AES_BLOCK_SIZE].copy_from_slice(&iv);
    result[AES_BLOCK_SIZE..AES_BLOCK_SIZE + data.len()].copy_from_slice(data);

    // Encrypt in place
    let ciphertext_len = cipher
        .encrypt_padded_mut::<Pkcs7>(&mut result[AES_BLOCK_SIZE..], data.len())
        .map_err(|e| SolidgateError::EncryptionError(format!("Encryption failed: {:?}", e)))?
        .len();

    // Truncate to actual size (IV + ciphertext)
    result.truncate(AES_BLOCK_SIZE + ciphertext_len);

    Ok(result)
}

/// Decrypt data using AES-256-CBC with PKCS7 padding
///
/// Expects data format: IV (16 bytes) + ciphertext
///
/// # Arguments
///
/// * `key` - 32-byte encryption key (AES-256)
/// * `encrypted_data` - Encrypted data with IV prepended
///
/// # Returns
///
/// Decrypted plaintext data
pub fn decrypt_cbc(key: &[u8], encrypted_data: &[u8]) -> Result<Vec<u8>> {
    if key.len() != 32 {
        return Err(SolidgateError::EncryptionError(format!(
            "Key must be 32 bytes for AES-256, got {}",
            key.len()
        )));
    }

    if encrypted_data.len() < AES_BLOCK_SIZE {
        return Err(SolidgateError::EncryptionError(
            "Encrypted data too short to contain IV".to_string(),
        ));
    }

    // Extract IV and ciphertext
    let (iv, ciphertext) = encrypted_data.split_at(AES_BLOCK_SIZE);

    // Create decryptor
    let cipher = Aes256CbcDec::new(key.into(), iv.into());

    // Create mutable buffer for decryption
    let mut buffer = ciphertext.to_vec();

    // Decrypt in place and remove PKCS7 padding
    let plaintext = cipher
        .decrypt_padded_mut::<Pkcs7>(&mut buffer)
        .map_err(|e| SolidgateError::EncryptionError(format!("Decryption failed: {:?}", e)))?;

    Ok(plaintext.to_vec())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_encrypt_decrypt_roundtrip() {
        let key = &[0u8; 32];
        let data = b"test payment data";

        let encrypted = encrypt_cbc(key, data).unwrap();
        assert_ne!(encrypted.as_slice(), data);
        assert!(encrypted.len() > data.len());

        let decrypted = decrypt_cbc(key, &encrypted).unwrap();
        assert_eq!(decrypted.as_slice(), data);
    }

    #[test]
    fn test_encrypt_invalid_key_length() {
        let key = &[0u8; 16]; // Wrong size
        let data = b"test data";

        let result = encrypt_cbc(key, data);
        assert!(result.is_err());
    }

    #[test]
    fn test_encrypt_empty_data() {
        let key = &[0u8; 32];
        let data = b"";

        let result = encrypt_cbc(key, data);
        assert!(result.is_err());
    }

    #[test]
    fn test_decrypt_invalid_key_length() {
        let key = &[0u8; 16]; // Wrong size
        let data = &[0u8; 32];

        let result = decrypt_cbc(key, data);
        assert!(result.is_err());
    }

    #[test]
    fn test_decrypt_data_too_short() {
        let key = &[0u8; 32];
        let data = &[0u8; 8]; // Less than IV size

        let result = decrypt_cbc(key, data);
        assert!(result.is_err());
    }

    #[test]
    fn test_encrypt_different_iv_each_time() {
        let key = &[0u8; 32];
        let data = b"test data";

        let encrypted1 = encrypt_cbc(key, data).unwrap();
        let encrypted2 = encrypt_cbc(key, data).unwrap();

        // Different IVs should produce different ciphertexts
        assert_ne!(encrypted1, encrypted2);

        // But both should decrypt to the same plaintext
        let decrypted1 = decrypt_cbc(key, &encrypted1).unwrap();
        let decrypted2 = decrypt_cbc(key, &encrypted2).unwrap();
        assert_eq!(decrypted1, decrypted2);
        assert_eq!(decrypted1.as_slice(), data);
    }

    #[test]
    fn test_encrypt_various_data_sizes() {
        let key = &[0u8; 32];

        // Test with data sizes that require different amounts of padding
        for size in [1, 15, 16, 17, 31, 32, 33, 100, 1000] {
            let data = vec![0xAB; size];
            let encrypted = encrypt_cbc(key, &data).unwrap();
            let decrypted = decrypt_cbc(key, &encrypted).unwrap();
            assert_eq!(decrypted, data);
        }
    }
}
