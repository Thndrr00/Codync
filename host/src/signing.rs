//! Signatures made with this computer's own identity: an artifact a person can check came from this
//! computer unchanged (`signArtifact`, `verifyArtifact`), and a plugin the owner approved
//! (`ownerSignature` at `approvePlugin`).
//!
//! The key is the Ed25519 one in `remote::identity` (the key phones already trust), so nothing new is
//! generated here and nothing leaves the computer. A signature covers the tagged subject and the
//! SHA-256 of the bytes, never the bytes themselves: the digest is what the artifact's details carry,
//! so a changed file never verifies against an old signature.

use crate::remote::identity::Identity;
use anyhow::{Context, Result, bail};
use base64::Engine as _;
use serde::{Deserialize, Serialize};
use sha2::{Digest as _, Sha256};

/// What this host writes today. `sha256` is kept readable for a signature made where no signing key
/// was available: it only proves the digest and the computer id, never who made it.
pub const ED25519: &str = "ed25519";
pub const SHA256: &str = "sha256";

/// One signature over a subject's SHA-256, as an artifact or a plugin carries it.
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct Signature {
    /// `ed25519`, or `sha256` for the fallback that has no key.
    pub algorithm: String,
    /// The public key that verifies it (`ed25519`), or this computer's id (`sha256`).
    pub key_id: String,
    /// The SHA-256 of the signed bytes, lowercase hex.
    pub sha256: String,
    /// The signature, base64 (`ed25519`), or the tagged digest, lowercase hex (`sha256`).
    pub signature: String,
    /// When it was made (epoch ms).
    pub signed_at: i64,
}

impl Signature {
    /// Whether this is the fallback that carries no key.
    pub fn is_fallback(&self) -> bool {
        self.algorithm == SHA256
    }
}

/// What an artifact's signature covers: its owner, its id and the version's SHA-256. The id keeps a
/// signature from moving to another artifact with the same bytes.
pub fn artifact_input(bot: &str, artifact: &str, sha256: &str) -> Vec<u8> {
    format!("codync-artifact\n{bot}\n{artifact}\n{sha256}").into_bytes()
}

/// What a plugin's signature covers: its id, its version and the payload's SHA-256.
pub fn plugin_input(id: &str, version: &str, sha256: &str) -> Vec<u8> {
    format!("codync-plugin\n{id}\n{version}\n{sha256}").into_bytes()
}

/// The fallback's tag, so a digest can never pass for an Ed25519 signature.
fn fallback_bytes(identity: Option<&Identity>, input: &[u8]) -> (String, String) {
    let computer = identity.map(Identity::computer_id).unwrap_or_default();
    let mut digest = Sha256::new();
    digest.update(format!("codync-sha256\n{computer}\n").as_bytes());
    digest.update(input);
    (hex(&digest.finalize()), computer)
}

/// Signs `input` with this computer's identity. `identity` is `None` only where the host has no key
/// yet: the fallback then carries the digest and the computer id, which is integrity, not identity.
pub fn sign(identity: Option<&Identity>, input: &[u8], sha256: &str) -> Signature {
    let signed_at = crate::store::now_ms();
    match identity {
        Some(identity) => {
            let signature = identity.sign(input);
            Signature {
                algorithm: ED25519.into(),
                key_id: identity.sign_pub_b64(),
                sha256: sha256.to_owned(),
                signature: base64::engine::general_purpose::STANDARD.encode(signature),
                signed_at,
            }
        }
        None => {
            let (signature, key_id) = fallback_bytes(None, input);
            Signature { algorithm: SHA256.into(), key_id, sha256: sha256.to_owned(), signature, signed_at }
        }
    }
}

/// Checks `signature` against `input` and its digest. An unknown algorithm is invalid, never trusted.
pub fn verify(identity: Option<&Identity>, input: &[u8], digest: &str, signature: &Signature) -> bool {
    if signature.sha256 != digest {
        return false;
    }
    match signature.algorithm.as_str() {
        ED25519 => {
            let expected = identity.map(Identity::sign_pub_b64).or_else(|| Some(signature.key_id.clone()));
            if expected.as_deref() != Some(signature.key_id.as_str()) {
                return false;
            }
            let Some(key) = public_key(&signature.key_id) else { return false };
            let Ok(bytes) = base64::engine::general_purpose::STANDARD.decode(&signature.signature) else {
                return false;
            };
            let Ok(bytes) = <[u8; 64]>::try_from(bytes.as_slice()) else { return false };
            let signature = ed25519_dalek::Signature::from_bytes(&bytes);
            key.verify_strict(input, &signature).is_ok()
        }
        SHA256 => {
            let computer = identity.map(Identity::computer_id).unwrap_or_default();
            let (expected, _) = fallback_bytes(identity, input);
            signature.key_id == computer && signature.signature == expected
        }
        _ => false,
    }
}

/// A public key from its base64 form, when it is one.
fn public_key(encoded: &str) -> Option<ed25519_dalek::VerifyingKey> {
    let bytes = base64::engine::general_purpose::URL_SAFE_NO_PAD.decode(encoded).ok()?;
    let bytes: [u8; 32] = bytes.as_slice().try_into().ok()?;
    ed25519_dalek::VerifyingKey::from_bytes(&bytes).ok()
}

/// Lowercase hex, the form every digest in the host uses.
pub fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|byte| format!("{byte:02x}")).collect()
}

/// The SHA-256 of `bytes`, lowercase hex.
pub fn digest(bytes: &[u8]) -> String {
    hex(&Sha256::digest(bytes))
}

/// Reads a signature from stored JSON, so a damaged one is refused instead of half understood.
pub fn parse(value: &serde_json::Value) -> Result<Signature> {
    let signature: Signature =
        serde_json::from_value(value.clone()).context("an artifact signature has the wrong shape")?;
    if signature.signature.is_empty() || signature.sha256.len() != 64 {
        bail!("an artifact signature is incomplete");
    }
    Ok(signature)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    fn identity() -> (Identity, PathBuf) {
        let dir = std::env::temp_dir().join(format!("codync-signing-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir_all(&dir).expect("a folder");
        (Identity::load_or_create(&dir).expect("identity"), dir)
    }

    #[test]
    fn an_artifact_signature_checks_the_digest_and_the_key() {
        let (identity, dir) = identity();
        let sha = digest(b"<html></html>");
        let input = artifact_input("b1", "a1", &sha);
        let signature = sign(Some(&identity), &input, &sha);
        assert_eq!(signature.algorithm, ED25519);
        assert!(verify(Some(&identity), &input, &sha, &signature));
        let other = artifact_input("b2", "a1", &sha);
        assert!(!verify(Some(&identity), &other, &sha, &signature), "another bot's artifact");
        assert!(!verify(Some(&identity), &input, &digest(b"changed"), &signature), "changed bytes");
        let mut damaged = signature.clone();
        damaged.signature = base64::engine::general_purpose::STANDARD.encode([0u8; 64]);
        assert!(!verify(Some(&identity), &input, &sha, &damaged));
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn the_fallback_is_a_digest_and_never_an_ed25519_signature() {
        let sha = digest(b"x");
        let input = plugin_input("od-logo", "1.0.0", &sha);
        let signature = sign(None, &input, &sha);
        assert_eq!(signature.algorithm, SHA256);
        assert!(signature.is_fallback());
        assert!(verify(None, &input, &sha, &signature));
        assert!(!verify(None, &plugin_input("od-logo", "1.0.1", &sha), &sha, &signature));
        let mut relabelled = signature.clone();
        relabelled.algorithm = ED25519.into();
        assert!(!verify(None, &input, &sha, &relabelled), "a digest is not a signature");
    }
}
