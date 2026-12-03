//! Bounded verification harnesses and executable security regression tests.
//! Kani harnesses require a compatible Kani toolchain; ordinary tests are not proofs.

#[cfg(kani)]
mod kani_verification {
    use crate::crypto::{decrypt, EncryptedData, VaultKey};

    // No randomness or expensive KDF in this harness. All nonce lengths other
    // than 12 in the bounded domain must be rejected, without panicking.
    #[kani::proof]
    #[kani::unwind(18)]
    fn invalid_nonce_rejected() {
        let len: usize = kani::any();
        kani::assume(len <= 16 && len != 12);
        let data = EncryptedData {
            nonce: vec![0; len],
            ciphertext: vec![],
        };
        assert!(decrypt(&data, &VaultKey::from_bytes([0; 32])).is_err());
    }
}

#[cfg(test)]
mod regression {
    use crate::crypto::{decrypt, encrypt, EncryptedData, VaultKey};

    #[test]
    fn malformed_inputs_are_errors_not_panics() {
        let key = VaultKey::from_bytes([1; 32]);
        for nonce_len in 0..=24 {
            for ciphertext_len in 0..16 {
                let data = EncryptedData {
                    nonce: vec![0; nonce_len],
                    ciphertext: vec![0; ciphertext_len],
                };
                assert!(decrypt(&data, &key).is_err());
            }
        }
    }

    #[test]
    fn roundtrip_tampering_and_wrong_key() {
        let key = VaultKey::from_bytes([1; 32]);
        let wrong_key = VaultKey::from_bytes([2; 32]);
        for len in [0, 1, 15, 16, 17, 64, 1024] {
            let plaintext = vec![0xA5; len];
            let mut data = encrypt(&plaintext, &key).expect("encryption must succeed");
            assert_eq!(decrypt(&data, &key).unwrap(), plaintext);
            assert!(decrypt(&data, &wrong_key).is_err());
            for i in 0..data.nonce.len() {
                data.nonce[i] ^= 1;
                assert!(decrypt(&data, &key).is_err());
                data.nonce[i] ^= 1;
            }
            for i in 0..data.ciphertext.len() {
                data.ciphertext[i] ^= 1;
                assert!(decrypt(&data, &key).is_err());
                data.ciphertext[i] ^= 1;
            }
        }
    }
}
