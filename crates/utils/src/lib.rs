use ed25519_dalek::{Signature as SignatureDalek, VerifyingKey};
use solana_sdk::bs58;
use uuid::Uuid;

pub fn create_nonce() -> String {
    Uuid::new_v4().to_string()
}
pub fn verify_signature(pubkey: String, nonce: String, signature: String) -> Result<bool, String> {
    let pubkey_bytes: [u8; 32] = match bs58::decode(pubkey).into_vec() {
        Ok(v) => match v.as_slice().try_into() {
            Ok(vv) => vv,
            Err(_e) => return Err("Error decoding pubkey".to_string()),
        },
        Err(_e) => return Err("Error decoding pubkey".to_string()),
    };

    let sig_bytes: [u8; 64] = match bs58::decode(signature).into_vec() {
        Ok(s) => match s.as_slice().try_into() {
            Ok(vv) => vv,
            Err(_e) => return Err("Not a valid signature".to_string()),
        },
        Err(_e) => return Err("Error decoding signature".to_string()),
    };

    let dalek_pubkey = match VerifyingKey::from_bytes(&pubkey_bytes) {
        Ok(key) => key,
        Err(_) => return Err("Not a valid Public Key".to_string()),
    };

    let dalek_sig: SignatureDalek = match Some(SignatureDalek::from_bytes(&sig_bytes)) {
        Some(e) => e,
        None => return Err("Not a valid Signature".to_string()),
    };

    let message = nonce.as_bytes();

    match dalek_pubkey.verify_strict(message, &dalek_sig) {
        Ok(_) => Ok(true),
        Err(_e) => return Err("Failed authentication".to_string()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_works() {}
}
