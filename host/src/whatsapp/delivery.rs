//! Routine delivery uses the existing link, pinned to its account and authorization generation.

use crate::hub::Hub;
use crate::routines::Output;
use crate::store::Store;
use anyhow::Result;
use serde_json::{Value, json};
use std::sync::Arc;

/// The linked account is still authorized, but nothing has entered the bridge yet.
#[derive(Debug)]
pub(crate) struct Unsent(pub anyhow::Error);

impl std::fmt::Display for Unsent {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "WhatsApp was not sent: {}", self.0)
    }
}
impl std::error::Error for Unsent {}

/// OpenBot 0.85.0: WhatsApp answered a post without confirming it. The post can be in the chat
/// already, so the agent must not count it as sent, must not post it again only because of this
/// error, and must tell the person to check the chat.
#[derive(Debug)]
pub(crate) struct Unconfirmed;

impl std::fmt::Display for Unconfirmed {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("WhatsApp did not confirm the message. It can be in the chat already, or it can be missing.")
    }
}
impl std::error::Error for Unconfirmed {}

pub(super) fn unsent(error: anyhow::Error, bound: bool) -> anyhow::Error {
    if bound { anyhow::Error::new(Unsent(error)) } else { error }
}

/// Why a WhatsApp post didn't reach its destination, as far as the person can tell. Kept small and
/// pure so the line shown to them is testable without a link or a bridge (OpenBot 14456/13597).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum DeliveryReason {
    /// The link or the bridge refused the send: nothing arrived.
    Unsent,
    /// The destination was a bare number: it needs its country code to be re-added.
    MissingCountryCode,
    /// The number was unlinked or its authorization was revoked before the send.
    Revoked,
}

/// The line shown under an answer when its WhatsApp post failed. OpenBot 14456 puts a short line
/// under the answer; 13597 adds a re-add hint when the contact was missing its country code. Pure
/// so both messages are tested without a network call.
pub(crate) fn delivery_notice(reason: DeliveryReason) -> Option<&'static str> {
    match reason {
        DeliveryReason::Unsent => Some("No se pudo entregar en WhatsApp."),
        DeliveryReason::MissingCountryCode => {
            Some("Ese contacto necesita el código de país: quítalo y vuelve a añadirlo como +código y número.")
        }
        DeliveryReason::Revoked => Some("Ese número de WhatsApp ya no está vinculado; no se envió nada."),
    }
}

/// The linked number as a messaging place: its writable allowlist, plus the owner's own chat, and
/// the bot it routes to (empty when the number still uses the default). A number with no allowlist
/// answers anyone but may only post to its own chat, so an agent can never pick an unallowed
/// contact. The link's generation and tokens never appear here.
pub(crate) fn places(store: &Store) -> Result<Vec<(String, Vec<String>, Vec<String>)>> {
    let Some(account) = store.kv_read("whatsapp.link.account")? else { return Ok(Vec::new()) };
    if account.is_empty() {
        return Ok(Vec::new());
    }
    let mut targets = super::settings::read_allowed(store)?
        .into_iter()
        .filter(|entry| super::settings::can_reply(Some(entry)))
        .map(|entry| entry.jid)
        .collect::<Vec<_>>();
    if !targets.iter().any(|jid| jid == &account) {
        targets.push(account.clone());
    }
    let bots = store.kv_read("whatsapp.bot")?.filter(|bot| !bot.is_empty()).into_iter().collect();
    Ok(vec![(account, targets, bots)])
}

pub(crate) fn matches(store: &Store, account: &str, expected: &Value) -> Result<bool> {
    let _configuration = crate::LockExt::locked(&store.connector_lock);
    matches_locked(store, account, expected)
}

/// Caller holds the connector lock through validation and receipt publication.
pub(super) fn matches_locked(store: &Store, account: &str, expected: &Value) -> Result<bool> {
    let current = store.kv_read("whatsapp.link.account")?;
    let epoch = store.kv_read("whatsapp.link.generation")?;
    Ok(!account.is_empty()
        && current.as_deref() == Some(account)
        && epoch.as_deref().is_some_and(|epoch| !epoch.is_empty())
        && expected == &json!([current, epoch]))
}

pub(crate) fn authorized(hub: &Hub, output: &Output, event: &Value) -> Result<bool> {
    matches(&hub.store, output.account.as_deref().unwrap_or_default(), &event["whatsappBinding"])
}

pub(crate) fn connected(hub: &Hub, account: Option<&str>) -> bool {
    hub.whatsapp.state.try_lock().is_ok_and(|state| state.state == "connected" && state.me.as_deref() == account)
}

pub(crate) async fn send(hub: &Arc<Hub>, output: &Output, event: &Value, text: &str) -> Result<()> {
    hub.whatsapp
        .send_bound_text(
            &hub.store,
            output.account.as_deref().unwrap_or_default(),
            &event["whatsappBinding"],
            output.target.trim(),
            text,
        )
        .await
}

/// Posts from an agent or routine through the same linked number a reply uses, with the same
/// generation check. The bridge sends plain text, so reply and mention markers are put in the text
/// by the caller; nothing is sent before the link still matches.
pub(crate) async fn post(hub: &Arc<Hub>, account: &str, to: &str, text: &str) -> Result<()> {
    let binding = {
        let _configuration = crate::LockExt::locked(&hub.store.connector_lock);
        hub.store.snapshot_whatsapp_output(&json!({}))?["whatsappBinding"].clone()
    };
    if !matches(&hub.store, account, &binding)? {
        anyhow::bail!("That WhatsApp number is no longer linked; nothing was posted.");
    }
    hub.whatsapp.send_bound_text(&hub.store, account, &binding, to, text).await
}

/// OpenBot 0.85.0: the agent's own post, which needs a confirmation. A post WhatsApp does not
/// confirm fails as [`Unconfirmed`] instead of counting as sent: the post can be in the chat
/// already, so the agent tells the person to check the chat and does not post it again only
/// because of this error. Routine results and files keep [`post`], which counts a slow
/// confirmation as sent; the caller only uses this for its `messaging_post` path.
pub(crate) async fn post_confirmed(hub: &Arc<Hub>, account: &str, to: &str, text: &str) -> Result<()> {
    match post(hub, account, to, text).await {
        Err(error) if error.is::<Unconfirmed>() => Err(anyhow::Error::new(Unconfirmed)),
        other => other,
    }
}

pub(crate) fn jid(value: &str) -> bool {
    let Some((id, domain)) = value.split_once('@') else { return false };
    !id.is_empty()
        && id.len() <= 80
        && id.split('-').all(|part| !part.is_empty() && part.bytes().all(|b| b.is_ascii_digit()))
        && (domain != "s.whatsapp.net" || !id.contains('-'))
        && matches!(domain, "s.whatsapp.net" | "g.us")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_undelivered_post_shows_a_line_under_the_answer() {
        let notice = delivery_notice(DeliveryReason::Unsent).expect("a delivery line");
        assert_eq!(notice, "No se pudo entregar en WhatsApp.");
        assert!(!notice.is_empty() && notice.len() < 120, "one short line fits under the answer");
    }

    #[test]
    fn a_contact_without_a_country_code_gets_a_readd_hint() {
        let hint = delivery_notice(DeliveryReason::MissingCountryCode).expect("a re-add hint");
        assert!(hint.contains("código de país"), "{hint}");
        assert!(hint.contains("añadir"), "{hint}");
        assert_ne!(hint, delivery_notice(DeliveryReason::Unsent).unwrap(), "a distinct cause gets a distinct line");
    }

    #[test]
    fn a_revoked_link_says_nothing_was_posted() {
        let notice = delivery_notice(DeliveryReason::Revoked).expect("a revocation line");
        assert!(notice.contains("no está vinculado"), "{notice}");
        assert!(notice.contains("no se envió nada"), "{notice}");
    }

    #[test]
    fn an_unconfirmed_post_is_its_own_error() {
        // openbot 0.85.0: the agent's post that WhatsApp does not confirm is neither sent nor a
        // plain failure; its line tells the person to look at the chat instead of posting again.
        let error = anyhow::Error::new(Unconfirmed);
        assert!(error.is::<Unconfirmed>());
        let line = error.to_string();
        assert!(line.contains("did not confirm"), "{line}");
        assert!(line.contains("check the chat") || line.contains("in the chat"), "{line}");
    }
}
