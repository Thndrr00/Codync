//! Signing an artifact and checking its signature: this computer's Ed25519 key over the version's
//! SHA-256 (`signArtifact`, `verifyArtifact`). The signature lives in the artifact's details and the
//! viewer shows it, so someone can tell a version this computer published was not changed since.
//!
//! A new version, or a restore, clears the signature: it covered bytes that are gone. Verifying
//! reads the file again, so a changed file never passes against an old signature, even if its details
//! were not touched.

use crate::chat::artifacts::{self, Artifact};
use crate::hub::Hub;
use crate::signing;
use anyhow::{Context, Result, bail, ensure};
use serde_json::{Value, json};
use std::sync::Arc;

/// `signArtifact {botId, artifactId}`: signs the current version and saves the signature with it.
pub async fn sign(hub: &Arc<Hub>, method: &str, b: &Value) -> Result<Value> {
    if method != "signArtifact" {
        bail!("unknown signing method {method}");
    }
    let (bot, id) = (
        b["botId"].as_str().context("`botId` is required")?,
        b["artifactId"].as_str().context("`artifactId` is required")?,
    );
    ensure!(hub.store.bot(bot)?.is_some_and(|row| !row.deleted), "unknown bot");
    let mut artifact = artifacts::get(&hub.store, bot, id).context("unknown artifact")?;
    ensure!(artifact.is_public(), "artifact is not yet published");
    let path = artifacts::html_path(bot, id)?;
    let size = artifact.size;
    let expected = artifact.sha256.clone();
    let bytes = tokio::task::spawn_blocking(move || std::fs::read(path)).await??;
    ensure!(u64::try_from(bytes.len())? == size, "the artifact is missing or damaged");
    let digest = signing::digest(&bytes);
    ensure!(digest == expected, "the artifact changed since it was published; publish it again first");
    let input = signing::artifact_input(&artifact.bot_id, &artifact.id, &digest);
    artifact.signature = Some(signing::sign(Some(&hub.identity), &input, &digest));
    artifacts::put(hub, &mut artifact)?;
    let signature = artifact.signature.clone();
    Ok(json!({"artifact": artifact, "signature": signature}))
}

/// `verifyArtifact {botId, artifactId}`: whether the version shown still matches its signature.
pub async fn verify(hub: &Arc<Hub>, method: &str, b: &Value) -> Result<Value> {
    if method != "verifyArtifact" {
        bail!("unknown signing method {method}");
    }
    let (bot, id) = (
        b["botId"].as_str().context("`botId` is required")?,
        b["artifactId"].as_str().context("`artifactId` is required")?,
    );
    let artifact = artifacts::get(&hub.store, bot, id).context("unknown artifact")?;
    Ok(check(hub, bot, &artifact).await)
}

/// The verdict for one artifact, as `verifyArtifact` answers it. A private artifact is simply not
/// signed: nothing outside its chat can read it.
async fn check(hub: &Arc<Hub>, bot: &str, artifact: &Artifact) -> Value {
    let Some(signature) = artifact.signature.clone() else {
        return json!({"valid": false, "reason": "not signed", "artifact": artifact});
    };
    if !artifact.is_public() {
        return json!({"valid": false, "reason": "not published", "signature": signature, "artifact": artifact});
    }
    let Ok(path) = artifacts::html_path(bot, &artifact.id) else {
        return json!({"valid": false, "reason": "missing", "signature": signature, "artifact": artifact});
    };
    let Ok(Ok(bytes)) = tokio::task::spawn_blocking(move || std::fs::read(path)).await else {
        return json!({"valid": false, "reason": "missing", "signature": signature, "artifact": artifact});
    };
    let digest = signing::digest(&bytes);
    if digest != artifact.sha256 {
        return json!({"valid": false, "reason": "changed", "signature": signature, "artifact": artifact});
    }
    let input = signing::artifact_input(&artifact.bot_id, &artifact.id, &digest);
    let valid = signing::verify(Some(&hub.identity), &input, &digest, &signature);
    json!({
        "valid": valid,
        "reason": if valid { "signed by this computer" } else { "signature doesn't match" },
        "signature": signature,
        "artifact": artifact,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::remote::identity::Identity;
    use crate::store::Store;
    use serde_json::json;
    use sha2::Digest as _;

    fn fixture() -> (Arc<Hub>, std::path::PathBuf) {
        let dir = std::env::temp_dir().join(format!("codync-artifact-sig-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir_all(&dir).expect("a folder");
        let store = Store::open(std::path::Path::new(":memory:")).expect("store");
        let cfg: crate::store::BotConfig =
            serde_json::from_value(json!({"id": "b1", "name": "Mika", "cwd": dir.display().to_string()})).unwrap();
        store.save_bot(&cfg).expect("bot");
        (Hub::new(store, "sig-test".into(), Identity::load_or_create(&dir).expect("identity"), "t".into(), 0), dir)
    }

    fn publish(hub: &Arc<Hub>, html: &str) -> Artifact {
        let mut artifact: Artifact = serde_json::from_value(json!({
            "id": uuid::Uuid::new_v4().to_string(), "botId": "b1", "title": "Report",
            "size": html.len(), "sha256": crate::chat::files::digest_hex(&sha2::Sha256::digest(html.as_bytes())),
            "createdAt": 1, "updatedAt": 1, "approval": "approved",
        }))
        .unwrap();
        let path = artifacts::html_path("b1", &artifact.id).unwrap();
        std::fs::create_dir_all(artifacts::root("b1")).unwrap();
        std::fs::write(path, html).unwrap();
        artifacts::put(hub, &mut artifact).unwrap();
        artifact
    }

    #[tokio::test]
    async fn signing_and_verifying_follow_the_bytes() {
        let (hub, dir) = fixture();
        let artifact = publish(&hub, "<html>one</html>");
        let signed = sign(&hub, "signArtifact", &json!({"botId": "b1", "artifactId": artifact.id})).await.unwrap();
        assert_eq!(signed["signature"]["algorithm"], "ed25519");
        let checked = verify(&hub, "verifyArtifact", &json!({"botId": "b1", "artifactId": artifact.id})).await.unwrap();
        assert_eq!(checked["valid"], true, "{checked}");
        // The file changing behind the details' back is what verification exists for.
        std::fs::write(artifacts::html_path("b1", &artifact.id).unwrap(), "<html>two</html>").unwrap();
        let changed = verify(&hub, "verifyArtifact", &json!({"botId": "b1", "artifactId": artifact.id})).await.unwrap();
        assert_eq!(changed["valid"], false);
        assert_eq!(changed["reason"], "changed");
        let _ = std::fs::remove_dir_all(dir);
    }

    #[tokio::test]
    async fn an_unsigned_artifact_says_so() {
        let (hub, dir) = fixture();
        let artifact = publish(&hub, "<html></html>");
        let checked = verify(&hub, "verifyArtifact", &json!({"botId": "b1", "artifactId": artifact.id})).await.unwrap();
        assert_eq!(checked["valid"], false);
        assert_eq!(checked["reason"], "not signed");
        let _ = std::fs::remove_dir_all(dir);
    }
}
