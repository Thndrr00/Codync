//! The encrypted envelope of a cloud backup: XChaCha20-Poly1305 under a key only this computer's
//! vault holds. The cloud sees the magic, a nonce and ciphertext, never the archive.
use anyhow::{Result, bail};
use chacha20poly1305::{
    XChaCha20Poly1305, XNonce,
    aead::{Aead, KeyInit, Payload},
};

const MAGIC: &[u8] = b"codync-backup/v1\n";

pub fn seal(key: &[u8; 32], plaintext: &[u8]) -> Result<Vec<u8>> {
    let cipher = XChaCha20Poly1305::new_from_slice(key).map_err(|_| anyhow::anyhow!("invalid backup key"))?;
    let mut nonce_bytes = [0u8; 24];
    getrandom::fill(&mut nonce_bytes).map_err(|_| anyhow::anyhow!("could not generate a backup nonce"))?;
    let nonce = XNonce::try_from(&nonce_bytes[..]).map_err(|_| anyhow::anyhow!("invalid backup nonce"))?;
    let sealed = cipher
        .encrypt(&nonce, Payload { msg: plaintext, aad: MAGIC })
        .map_err(|_| anyhow::anyhow!("could not encrypt the backup"))?;
    let mut out = Vec::with_capacity(MAGIC.len() + nonce_bytes.len() + sealed.len());
    out.extend_from_slice(MAGIC);
    out.extend_from_slice(&nonce_bytes);
    out.extend_from_slice(&sealed);
    Ok(out)
}

pub fn open(key: &[u8; 32], envelope: &[u8]) -> Result<Vec<u8>> {
    let Some(rest) = envelope.strip_prefix(MAGIC) else { bail!("That isn't a Codync backup") };
    if rest.len() < 24 {
        bail!("That backup is cut short");
    }
    let (nonce, ciphertext) = rest.split_at(24);
    let cipher = XChaCha20Poly1305::new_from_slice(key).map_err(|_| anyhow::anyhow!("invalid backup key"))?;
    let plain = cipher
        .decrypt(
            &XNonce::try_from(nonce).map_err(|_| anyhow::anyhow!("invalid backup nonce"))?,
            Payload { msg: ciphertext, aad: MAGIC },
        )
        .map_err(|_| anyhow::anyhow!("This backup key doesn't open the file"))?;
    Ok(plain)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_backup_opens_only_with_its_key_and_is_not_plaintext() {
        let key = [7u8; 32];
        let sealed = seal(&key, b"bots and memory").unwrap();
        assert!(!sealed.windows(4).any(|w| w == b"bots"));
        assert_eq!(open(&key, &sealed).unwrap(), b"bots and memory");
        assert!(open(&[8u8; 32], &sealed).is_err());
        assert!(open(&key, b"not a backup").is_err());
    }
}
