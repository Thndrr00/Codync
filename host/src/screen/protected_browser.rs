//! Windows-only owner-driven secret delivery. The external CUA driver never sees a secret.
use super::Screen;
use crate::{agent::process::Process, hub::Hub};
use anyhow::{Context, Result, bail, ensure};
use serde::Deserialize;
use serde_json::{Value, json};
use std::{path::PathBuf, time::Duration};
pub(crate) mod pipe;
use pipe::rpc;
const FILL: &str = include_str!("protected-fill.js");
pub(super) struct Browser {
    id: String,
    process: Process,
    folder: PathBuf,
    pipe: pipe::Pipe,
    target: String,
    context: String,
    /// A named profile keeps its sign-ins between entries; a fresh one is deleted on close.
    persistent: bool,
    /// The loopback relay of this profile's proxy; dropped with the browser.
    relay: Option<crate::browser::proxy::Relay>,
}
#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Request {
    id: String,
    #[serde(default)]
    login_id: Option<String>,
    #[serde(default)]
    code: Option<String>,
}

pub async fn call(hub: &std::sync::Arc<Hub>, method: &str, body: Value) -> Result<Value> {
    let _operation = hub.screen.protected_operation.lock().await;
    let request: Request = serde_json::from_value(body)?;
    let state = hub.screen.protected_state();
    ensure!(state["id"] == request.id, "Protected entry changed; refresh before continuing");
    let bot = state["botId"].as_str().context("Protected entry has no bot")?;
    let site = state["site"].as_str().context("Protected entry has no origin")?;
    let profile = hub
        .store
        .bot(bot)?
        .filter(|row| !row.deleted && row.config.computer && row.config.computer_permissions.browser)
        .and_then(|row| row.config.browser_profile);
    ensure!(
        hub.store
            .bot(bot)?
            .is_some_and(|row| !row.deleted && row.config.computer && row.config.computer_permissions.browser),
        "Desktop permission is required"
    );
    let mut current = hub.screen.protected_browser.lock().await;
    ensure!(hub.screen.protected_state()["id"] == request.id, "Protected entry changed");
    if method == "openProtectedBrowser" {
        ensure!(request.code.is_none() && request.login_id.is_none(), "Opening a browser accepts no secret");
        if let Some(browser) = current.as_mut() {
            if browser.id.is_empty() {
                destroy(browser).await?;
                *current = None;
            } else {
                ensure!(
                    browser.id == request.id && !browser.process.exited()?,
                    "Close this protected entry before opening another browser"
                );
                return Ok(json!({"opened":true}));
            }
        }
        hub.screen.driver.cancel().await?;
        *current = Some(
            tokio::time::timeout(Duration::from_secs(20), open(hub, &request.id, site, bot, profile.as_deref()))
                .await
                .context("Protected browser opening timed out")??,
        );
        return Ok(
            json!({"opened":true,"instruction":"Use this isolated browser, focus its password or one-time-code field, then return to confirm filling. The original browser is never targeted."}),
        );
    }
    let browser =
        current.as_mut().filter(|browser| browser.id == request.id).context("Open the protected browser first")?;
    ensure!(!browser.process.exited()?, "Protected browser closed; finish this entry and start again");
    let kind = if method == "fillProtectedCode" { "code" } else { "password" };
    let operation = async {
        let socket = &mut browser.pipe;
        let attached =
            rpc(socket, "Target.attachToTarget", json!({"targetId":browser.target,"flatten":true}), None).await?;
        let session = attached["sessionId"].as_str().context("Could not bind protected browser")?;
        let focus = rpc(
            socket,
            "Runtime.evaluate",
            json!({"expression":"document.activeElement","objectGroup":"protected-entry","silent":true}),
            Some(session),
        )
        .await?;
        let object = focus["result"]["objectId"].as_str().context("Focus a password or one-time-code input first")?;
        let base = json!({"objectId":object,"functionDeclaration":FILL,"arguments":[{"value":site},{"value":kind}],"returnByValue":true,"silent":true});
        let probe = rpc(socket, "Runtime.callFunctionOn", base.clone(), Some(session)).await?;
        let checked = probe["result"]["value"].clone();
        ensure!(
            checked["ready"] == true && checked["origin"] == site,
            "Focus the correct protected field on the exact approved HTTPS origin"
        );
        if kind == "password" {
            let chosen = checked["chosen"].as_i64().and_then(|i| usize::try_from(i).ok());
            let fields: Vec<Value> = checked["fields"].as_array().cloned().unwrap_or_default();
            ensure!(
                chosen == password_field(&fields),
                "The password field changed before delivery; nothing was confirmed"
            );
        }
        if kind == "code" {
            // openbot triage-19740: the same re-decision over the page-text walk, so a changed DOM
            // cannot point a code at another box.
            let chosen = checked["chosen"].as_i64().and_then(|i| usize::try_from(i).ok());
            let fields: Vec<Value> = checked["fields"].as_array().cloned().unwrap_or_default();
            ensure!(
                chosen == code_field(&fields),
                "The code field changed before delivery; nothing was confirmed"
            );
        }
        let secret = if kind == "code" {
            ensure!(request.login_id.is_none(), "A code request accepts no login");
            let code = request.code.as_deref().context("Code is required")?;
            ensure!(
                (4..=32).contains(&code.len()) && code.bytes().all(|byte| byte.is_ascii_alphanumeric() || byte == b'-'),
                "Invalid one-time code"
            );
            zeroize::Zeroizing::new(code.to_owned())
        } else {
            ensure!(request.code.is_none(), "A password request accepts no code");
            let login =
                crate::market::logins::get(&hub.store, request.login_id.as_deref().context("Choose a saved login")?)?;
            ensure!(
                login.site == crate::market::logins::normalize_site(site),
                "The saved login belongs to another website"
            );
            zeroize::Zeroizing::new(crate::market::passwords::resolve(&hub.store, &login.password).await?)
        };
        ensure!(hub.screen.protected_state()["id"] == request.id, "Protected entry changed");
        ensure!(
            hub.store
                .bot(bot)?
                .is_some_and(|row| !row.deleted && row.config.computer && row.config.computer_permissions.browser),
            "Desktop permission was revoked"
        );
        let mut fill = base;
        fill["arguments"]
            .as_array_mut()
            .context("Invalid private fill request")?
            .push(json!({"value":secret.as_str()}));
        let result = rpc(socket, "Runtime.callFunctionOn", fill, Some(session)).await?;
        ensure!(
            result["result"]["value"] == "filled",
            "The field changed before delivery; nothing is confirmed. Check it yourself before retrying"
        );
        anyhow::Ok(
            json!({"filled":true,"instruction":"The value was delivered to the approved field. Submit it yourself; Codync computer tools remain paused."}),
        )
    };
    tokio::time::timeout(Duration::from_secs(15), operation).await.context(
        "Secret delivery timed out; outcome unknown. Check the protected browser; do not retry automatically",
    )?
}

pub(super) async fn release(screen: &Screen, id: &str, keep_session: bool) -> Result<&'static str> {
    let mut current = screen.protected_browser.lock().await;
    if let Some(browser) = current.as_mut() {
        if browser.id.is_empty() {
            return Ok("none");
        }
        ensure!(browser.id == id, "Protected browser changed");
        if keep_session && !browser.process.exited()? {
            match tokio::time::timeout(Duration::from_secs(10), reset_private_pages(browser)).await {
                Ok(Ok(())) => return Ok("preserved"),
                _ => {
                    tracing::warn!(
                        "Private browser pages could not be reset; closing the entire owned browser instead"
                    );
                }
            }
        }
        destroy(browser).await?;
        *current = None;
        return Ok("closed");
    }
    Ok("none")
}
async fn reset_private_pages(browser: &mut Browser) -> Result<()> {
    let socket = &mut browser.pipe;
    let initial = rpc(socket, "Target.getTargets", json!({}), None).await?;
    let pages = initial["targetInfos"].as_array().context("Could not inspect private pages")?;
    ensure!(
        pages
            .iter()
            .filter(|target| target["type"] == "page")
            .all(|target| target["browserContextId"] == browser.context),
        "A page is outside the private session"
    );
    let blank = rpc(
        socket,
        "Target.createTarget",
        json!({"url":"about:blank","browserContextId":browser.context,"newWindow":true}),
        None,
    )
    .await?;
    let blank = blank["targetId"].as_str().context("Could not create a clean private page")?.to_owned();
    for _ in 0..3 {
        let targets = rpc(socket, "Target.getTargets", json!({}), None).await?;
        let pages = targets["targetInfos"].as_array().context("Could not inspect private pages")?;
        let mut closed = false;
        for page in pages.iter().filter(|target| target["type"] == "page") {
            ensure!(page["browserContextId"] == browser.context, "Unexpected browser context");
            let id = page["targetId"].as_str().context("Unidentified private page")?;
            if id == blank {
                continue;
            }
            let result = rpc(socket, "Target.closeTarget", json!({"targetId":id}), None).await?;
            ensure!(result["success"] == true, "Could not close a private page");
            closed = true;
        }
        if !closed {
            ensure!(
                pages.iter().any(|target| target["targetId"] == blank
                    && target["type"] == "page"
                    && target["url"] == "about:blank"
                    && target["browserContextId"] == browser.context
                    && target.get("openerId").is_none()),
                "Clean private page changed"
            );
            ensure!(
                pages.iter().all(|target| target["type"] == "browser" || target["targetId"] == blank),
                "Unverified browser targets survived private page reset"
            );
            browser.target = blank;
            return Ok(());
        }
    }
    bail!("Private pages continued changing during handback")
}
pub(super) async fn handed_back(screen: &Screen, id: &str) {
    if let Some(browser) = screen.protected_browser.lock().await.as_mut()
        && browser.id == id
    {
        browser.id.clear();
    }
}
async fn destroy(browser: &mut Browser) -> Result<()> {
    browser.process.terminate_owned().await?;
    if !browser.persistent
        && let Err(error) = remove_profile(&browser.folder)
    {
        tracing::warn!(%error,"Could not remove closed protected browser profile");
    }
    Ok(())
}
fn remove_profile(folder: &std::path::Path) -> Result<()> {
    if !folder.try_exists()? {
        return Ok(());
    }
    let parent = crate::service::data_dir().join("protected-browsers").canonicalize()?;
    let folder = folder.canonicalize()?;
    ensure!(folder.starts_with(&parent) && folder != parent, "Invalid protected browser directory");
    std::fs::remove_dir_all(folder)?;
    Ok(())
}

async fn open(hub: &std::sync::Arc<Hub>, id: &str, site: &str, bot: &str, profile: Option<&str>) -> Result<Browser> {
    let exe = browser_executable().context("Install Chrome or Edge to use protected browser entry")?;
    crate::market::vault::unlock(hub.clone()).await?;
    let relay = match crate::browser::proxy::load(&hub.store, bot)? {
        Some(proxy) => Some(crate::browser::proxy::start(proxy).await?),
        None => None,
    };
    let proxy = relay.as_ref().map(|relay| format!("http://127.0.0.1:{}", relay.port));
    let parent = crate::service::data_dir().join("protected-browsers");
    std::fs::create_dir_all(&parent)?;
    let named = profile.map(profile_slug).filter(|name| !name.is_empty());
    let (folder, persistent) = if let Some(name) = named {
        let folder = parent.join("profiles").join(profile_slug(bot)).join(name);
        std::fs::create_dir_all(&folder)?;
        (folder, true)
    } else {
        let folder = parent.join(uuid::Uuid::new_v4().to_string());
        std::fs::create_dir(&folder)?;
        (folder, false)
    };
    let (process, mut socket) = pipe::spawn(&exe, &folder, proxy.as_deref())?;
    let targets = rpc(&mut socket, "Target.getTargets", json!({}), None).await?;
    let context = rpc(&mut socket, "Target.createBrowserContext", json!({"disposeOnDetach":false}), None).await?;
    let context = context["browserContextId"]
        .as_str()
        .filter(|id| !id.is_empty())
        .context("The browser did not create an owned private context")?
        .to_owned();
    let target =
        rpc(&mut socket, "Target.createTarget", json!({"url":site,"browserContextId":context,"newWindow":true}), None)
            .await?;
    let target = target["targetId"].as_str().context("Missing protected tab")?.to_owned();
    for page in targets["targetInfos"].as_array().into_iter().flatten().filter(|page| page["type"] == "page") {
        rpc(&mut socket, "Target.closeTarget", json!({"targetId":page["targetId"]}), None).await?;
    }
    Ok(Browser { id: id.into(), process, folder, pipe: socket, target, context, persistent, relay })
}

/// Pure mirror of `password_field` in protected-fill.js: the index of the input that really takes a
/// password on a page hiding it behind a masked decoy. Descriptors carry no field values.
fn password_field(fields: &[Value]) -> Option<usize> {
    let mut best = None;
    let mut score = 0;
    for (index, field) in fields.iter().enumerate() {
        if field["visible"] != true
            || field["disabled"] == true
            || field["readOnly"] == true
            || field["hidden"] == true
            || field["inert"] == true
        {
            continue;
        }
        let password = field["type"].as_str() == Some("password");
        let masked = field["masked"] == true;
        if !password && !masked {
            continue;
        }
        let rank = i32::from(field["autocomplete"].as_str() == Some("current-password")) * 4
            + i32::from(password) * 2
            + i32::from(masked);
        if best.is_none_or(|_| rank > score) {
            best = Some(index);
            score = rank;
        }
    }
    best
}

/// openbot triage-19740: pure mirror of `code_field` in protected-fill.js. A box that names itself wins
/// first; when none does, the text of the nearest part of the page around each box decides, and a page
/// that says the code arrives by email or SMS keeps its boxes refused. No descriptor carries a value.
fn code_field(fields: &[Value]) -> Option<usize> {
    let usable = |field: &Value| {
        field["visible"] == true
            && field["disabled"] != true
            && field["readOnly"] != true
            && field["hidden"] != true
            && field["inert"] != true
            && matches!(field["type"].as_str(), Some("text" | "password" | "tel" | "number"))
    };
    let any = |text: &str, needles: &[&str]| needles.iter().any(|needle| text.contains(*needle));
    let own = |field: &Value| {
        format!(
            "{} {} {} {}",
            field["autocomplete"].as_str().unwrap_or_default(),
            field["label"].as_str().unwrap_or_default(),
            field["placeholder"].as_str().unwrap_or_default(),
            field["name"].as_str().unwrap_or_default()
        )
        .to_lowercase()
    };
    let around = |field: &Value| field["context"].as_str().unwrap_or_default().to_lowercase();
    let signalled = ["authenticator", "verification", "one-time", "one time", "2fa", "twofa", "otp"];
    // openbot 0.84.0 triage-21797: `name` joins the words checked, so a box named only "twofa" ranks.
    let own_rank = |field: &Value| {
        let text = own(field);
        i32::from(field["autocomplete"].as_str() == Some("one-time-code")) * 4
            + i32::from(any(&text, &signalled)) * 2
            + i32::from(any(&text, &["pin", "code", "passcode"]))
    };
    let messaged = ["e-mail", "e mail", "email", "sms", "text message", "texted"];
    // openbot triage-19740: a page that says the code arrives by email or SMS refuses its code boxes,
    // whatever the box calls itself.
    let refused = |field: &Value| any(&around(field), &messaged);
    let mut best = None;
    let mut score = -1;
    for (index, field) in fields.iter().enumerate() {
        if !usable(field) || refused(field) {
            continue;
        }
        let rank = own_rank(field);
        if rank > score {
            (best, score) = (Some(index), rank);
        }
    }
    if score >= 1 {
        return best;
    }
    let page = ["code", "verification", "verify", "confirmation", "authenticator", "2fa", "twofa", "one-time"];
    let mut best = None;
    let mut score = -1;
    for (index, field) in fields.iter().enumerate() {
        if !usable(field) || refused(field) {
            continue;
        }
        let text = around(field);
        let marked = text.chars().filter(|c| matches!(*c, '•' | '*' | '·' | '#' | '…')).count() >= 2
            || text.contains('…');
        let masked = marked && (text.contains('@') || text.chars().filter(char::is_ascii_digit).count() >= 4);
        let rank = i32::from(any(&text, &page) || text.contains("one time")) * 2 + i32::from(masked);
        if rank > score {
            (best, score) = (Some(index), rank);
        }
    }
    if score >= 1 { best } else { None }
}

/// A safe folder name for a bot or profile label.
fn profile_slug(value: &str) -> String {
    value
        .trim()
        .to_lowercase()
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() { c } else { '-' })
        .collect::<String>()
        .trim_matches('-')
        .to_owned()
        .chars()
        .take(40)
        .collect()
}
pub(crate) fn browser_executable() -> Option<PathBuf> {
    for root in ["PROGRAMFILES", "PROGRAMFILES(X86)", "LOCALAPPDATA"] {
        let Some(root) = std::env::var_os(root) else { continue };
        for path in ["Microsoft/Edge/Application/msedge.exe", "Google/Chrome/Application/chrome.exe"] {
            let path = PathBuf::from(&root).join(path);
            if path.is_file() {
                return Some(path);
            }
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::{code_field, password_field, profile_slug};
    use serde_json::{Value, json};

    #[test]
    fn profile_and_bot_names_make_safe_short_folders() {
        assert_eq!(profile_slug(" Client A "), "client-a");
        assert_eq!(profile_slug("acme/../etc"), "acme----etc");
        assert_eq!(profile_slug(&"x".repeat(80)).len(), 40);
    }

    #[test]
    fn the_real_password_field_wins_over_a_masked_decoy() {
        let field = |kind: &str, autocomplete: &str, masked: bool| {
            json!({"type":kind,"autocomplete":autocomplete,"masked":masked,
                "visible":true,"disabled":false,"readOnly":false,"hidden":false,"inert":false})
        };
        let decoy = field("text", "off", true);
        let real = field("password", "", false);
        assert_eq!(password_field(&[decoy.clone(), real.clone()]), Some(1), "a password input beats a mask");
        let explicit = field("password", "current-password", false);
        assert_eq!(password_field(&[explicit, real]), Some(0), "current-password wins outright");
        assert_eq!(password_field(&[field("text", "off", false)]), None, "a plain text box is not a password");
        let hidden = json!({"type":"password","autocomplete":"current-password","masked":false,
            "visible":false,"disabled":false,"readOnly":false,"hidden":false,"inert":false});
        assert_eq!(password_field(&[hidden, decoy]), Some(1), "an invisible field never receives a secret");
    }

    /// openbot triage-19740: the descriptors a code step carries, with the page text around the box.
    fn code(kind: &str, autocomplete: &str, label: &str, context: &str) -> Value {
        json!({"type":kind,"autocomplete":autocomplete,"label":label,"name":"","placeholder":"",
            "context":context,"masked":false,"visible":true,"disabled":false,"readOnly":false,
            "hidden":false,"inert":false})
    }

    #[test]
    fn a_box_named_only_code_on_a_verification_page_is_found() {
        assert_eq!(code_field(&[code("text", "off", "Code", "")]), Some(0), "the label Code is enough alone");
        let authenticator = "Enter the code from your authenticator app";
        assert_eq!(code_field(&[code("tel", "off", "", authenticator)]), Some(0), "the page text names the step");
        assert_eq!(code_field(&[code("text", "off", "", "Check your confirmation code")]), Some(0));
        assert_eq!(code_field(&[code("text", "off", "", "Enter the code sent to j•••@example.com")]), Some(0));
    }

    #[test]
    fn a_box_on_a_page_that_sends_the_code_by_sms_or_email_is_refused() {
        let sms = "We sent a code by SMS to your phone";
        assert_eq!(code_field(&[code("text", "off", "Code", sms)]), None, "the page says SMS, nothing is filled");
        assert_eq!(code_field(&[code("text", "off", "", "Enter the code we emailed you")]), None);
        assert_eq!(code_field(&[code("tel", "off", "", "Check the text message with your code")]), None);
        assert_eq!(code_field(&[code("text", "one-time-code", "", sms)]), None, "the delivered-code page refuses");
    }

    #[test]
    fn a_plain_login_form_with_no_code_wording_is_unchanged() {
        let sign_in = "Sign in to your account";
        let email = code("text", "off", "Email", sign_in);
        let password = code("password", "current-password", "Password", sign_in);
        assert_eq!(code_field(&[email, password]), None);
    }

    #[test]
    fn an_explicit_one_time_code_box_still_wins_over_a_page_text_box() {
        let around = "Enter the code from your authenticator app";
        let otp = code("text", "one-time-code", "Code", around);
        let plain = code("text", "off", "Code", around);
        assert_eq!(code_field(&[plain.clone(), otp.clone()]), Some(1));
        assert_eq!(code_field(&[otp, plain]), Some(0));
    }
}
