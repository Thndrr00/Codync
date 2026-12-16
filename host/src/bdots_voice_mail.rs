#![allow(dead_code, clippy::pedantic, clippy::style, clippy::perf)]

//! Pure helpers ported from Coucou's `NotchBuddy/Sources/App/Voice/VoiceQuery.swift` (the mail half): a
//! spoken "send this file to Tana, subject ..., body ..." becomes a request, and the guided answers fill in
//! who, the subject, the text and the attachment.
//!
//! The phrase is read on its normalised form — lowercased, accents folded, punctuation turned into spaces —
//! so the same words match whether the recogniser wrote "Tana" or "tana". A mail without a recipient stays a
//! guided mail, and a body marker such as "saying that" is not the text but what the mail should say, for
//! the model to write it. Only `botInsights` uses this.
//!
//! `bdots_entity_resolve::normalise` folds the text and `bdots_voice_intents` owns the mail fields; this
//! reads the spoken request.

use serde_json::{Value, json};
use std::cmp::Reverse;

/// The verbs that start a mail.
pub const SEND_VERBS: [&str; 15] = [
    "envoie", "envoyer", "envoies", "envoyes", "ecris", "ecrire", "ecrit", "redige", "rediger", "send", "email",
    "mail", "write", "compose", "draft",
];

/// The words that make it a mail.
pub const MAIL_WORDS: [&str; 6] = ["mail", "email", "mel", "courriel", "emails", "mails"];

/// The words that make it an attachment.
pub const FILE_WORDS: [&str; 10] =
    ["fichier", "image", "photo", "document", "pdf", "file", "picture", "screenshot", "capture", "video"];

/// Where the subject starts.
pub const SUBJECT_MARKERS: [&str; 10] = [
    "en objet",
    "comme objet",
    "avec l objet",
    "avec pour objet",
    "objet",
    "en titre",
    "sujet",
    "with the subject",
    "subject",
    "titled",
];

/// Where the text, or what it should say, starts.
pub const BODY_MARKERS: [&str; 19] = [
    "en description",
    "description",
    "corps du mail",
    "en texte",
    "avec le texte",
    "pour lui dire que",
    "pour lui dire",
    "pour dire que",
    "en disant que",
    "en disant",
    "qui dit",
    "with the text",
    "body",
    "saying that",
    "saying",
    "that says",
    "to say that",
    "to say",
    "telling",
];

/// The body markers that describe the mail instead of dictating it.
pub const INSTRUCTION_MARKERS: [&str; 10] = [
    "pour lui dire que",
    "pour lui dire",
    "pour dire que",
    "en disant que",
    "en disant",
    "saying that",
    "saying",
    "to say that",
    "to say",
    "telling",
];

/// The spoken words that name a folder, and the folder each names.
pub const FOLDERS: [(&str, &str); 9] = [
    ("telechargements", "downloads"),
    ("telechargement", "downloads"),
    ("downloads", "downloads"),
    ("bureau", "desktop"),
    ("desktop", "desktop"),
    ("documents", "documents"),
    ("photos", "pictures"),
    ("images", "pictures"),
    ("pictures", "pictures"),
];

/// The extensions a spoken "point png" may close.
pub const EXTENSIONS: [&str; 11] = ["png", "jpg", "jpeg", "pdf", "heic", "gif", "mov", "mp4", "docx", "zip", "txt"];

/// The words that end a recipient or a file name.
const STOP: [&str; 20] = [
    "le", "la", "les", "l", "des", "du", "de", "dans", "from", "in", "par", "en", "et", "and", "pour", "que", "qu",
    "the", "mon", "ma",
];

/// A spoken mail: who, what, and what it should say.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct MailRequest {
    pub recipient: String,
    pub file: Option<String>,
    pub folder: Option<&'static str>,
    pub subject: Option<String>,
    pub body: Option<String>,
    /// What the mail is about, for the model to write ("the image is ready").
    pub instruction: Option<String>,
}

/// Whether a word starts a mail.
pub fn is_send_verb(word: &str) -> bool {
    SEND_VERBS.contains(&word)
}

/// Whether a word makes it a mail.
pub fn is_mail_word(word: &str) -> bool {
    MAIL_WORDS.contains(&word)
}

/// Whether a word makes it an attachment.
pub fn is_file_word(word: &str) -> bool {
    FILE_WORDS.contains(&word)
}

/// The folder a word names, when it names one.
pub fn folder_of(word: &str) -> Option<&'static str> {
    FOLDERS.iter().find(|(spoken, _)| *spoken == word).map(|(_, folder)| *folder)
}

/// Whether a word, or the first of them, holds an address as it is.
fn has_address(words: &[&str]) -> bool {
    words.iter().any(|word| word.contains('@'))
}

/// Whether the words spell an address out loud ("tana arobase gmail point com").
pub fn is_spelled_email(words: &[&str]) -> bool {
    let normalized: Vec<String> = words.iter().map(|word| normalize(word)).collect();
    normalized.iter().any(|word| word == "arobase")
        || (normalized.iter().any(|word| word == "at")
            && normalized.iter().any(|word| word == "dot" || word == "point"))
}

/// An address said out loud, when it is one: "tana arobase gmail point com" gives "tana@gmail.com".
pub fn spoken_email(text: &str) -> Option<String> {
    let mut padded = format!(" {} ", text.to_lowercase());
    for (spoken, symbol) in [
        (" arobase ", "@"),
        (" at ", "@"),
        (" point ", "."),
        (" dot ", "."),
        (" tiret ", "-"),
        (" dash ", "-"),
        (" underscore ", "_"),
    ] {
        padded = padded.replace(spoken, symbol);
    }
    let address: String = padded.chars().filter(|ch| !ch.is_whitespace() && !".,;:!?".contains(*ch)).collect();
    let (local, domain) = address.split_once('@')?;
    if local.is_empty() || domain.contains('@') || !local.chars().all(is_address_char) {
        return None;
    }
    let (host, top) = domain.rsplit_once('.')?;
    if host.is_empty() || top.len() < 2 || !top.chars().all(|ch| ch.is_ascii_alphabetic()) {
        return None;
    }
    if !domain.chars().all(|ch| is_address_char(ch) || ch == '.') {
        return None;
    }
    Some(address)
}

/// The characters an address may hold.
fn is_address_char(ch: char) -> bool {
    ch.is_ascii_alphanumeric() || "._%+-".contains(ch)
}

/// The normalised form of a text.
fn normalize(text: &str) -> String {
    crate::bdots_entity_resolve::normalise(text)
}

/// The first whole-word marker of a list, and where it is.
pub fn first_marker(text: &str, markers: &[&'static str]) -> Option<(usize, usize, &'static str)> {
    let mut best: Option<(usize, usize, &'static str)> = None;
    for marker in markers {
        if let Some(start) = find_words(text, marker) {
            let end = start + marker.len();
            let earlier = best
                .is_none_or(|(best_start, best_end, _)| start < best_start || (start == best_start && end > best_end));
            if earlier {
                best = Some((start, end, marker));
            }
        }
    }
    best
}

/// Where a phrase starts in a normalised text, on word boundaries.
fn find_words(text: &str, phrase: &str) -> Option<usize> {
    let bytes = text.as_bytes();
    let mut from = 0;
    while let Some(found) = text[from..].find(phrase) {
        let start = from + found;
        let end = start + phrase.len();
        let before_ok = start == 0 || !bytes[start - 1].is_ascii_alphanumeric();
        let after_ok = end == bytes.len() || !bytes[end].is_ascii_alphanumeric();
        if before_ok && after_ok {
            return Some(start);
        }
        from = end.max(start + 1);
        if from >= text.len() {
            break;
        }
    }
    None
}

/// A free text without the spaces and punctuation around it.
pub fn clean_text(text: &str) -> String {
    text.trim_matches(|ch: char| ch.is_whitespace() || ".,;:!?\"'".contains(ch)).to_owned()
}

/// The cut that ends exactly after a lead phrase, whatever its case and accents.
fn cut_after_lead(text: &str, lead: &str) -> Option<usize> {
    let mut cuts: Vec<usize> =
        text.char_indices().filter(|(_, ch)| ch.is_whitespace()).map(|(index, _)| index).collect();
    cuts.push(text.len());
    cuts.into_iter().find(|cut| normalize(&text[..*cut]) == lead)
}

/// The text without any lead phrase at its start, repeatedly.
pub fn strip_lead(raw: &str, leads: &[&str]) -> String {
    let mut text = raw.trim().to_owned();
    let mut sorted: Vec<&str> = leads.to_vec();
    sorted.sort_by_key(|lead| Reverse(lead.split_whitespace().count()));
    loop {
        text = text
            .trim_start_matches(|ch: char| ch.is_whitespace() || ",:;-".contains(ch))
            .trim_end_matches(|ch: char| ch.is_whitespace() || ",:;-".contains(ch))
            .to_owned();
        let cut = sorted.iter().find_map(|lead| cut_after_lead(&text, lead));
        match cut {
            Some(cut) => text = text[cut..].to_owned(),
            None => break,
        }
    }
    text.trim().to_owned()
}

/// The text between a marker and the next one, cleaned.
fn segment(text: &str, marker: (usize, usize, &'static str), other: Option<(usize, usize, &'static str)>) -> String {
    let end = match other {
        Some((start, _, _)) if start > marker.0 => start,
        _ => text.len(),
    };
    clean_text(&text[marker.1..end.max(marker.1)])
}

/// The mail a spoken request asks for, when it asks for one.
pub fn mail(of: &str) -> Option<MailRequest> {
    let text = normalize(of);
    if text.is_empty() {
        return None;
    }
    let subject_marker = first_marker(&text, &SUBJECT_MARKERS);
    let body_marker = first_marker(&text, &BODY_MARKERS);
    let cut = [subject_marker.map(|(start, _, _)| start), body_marker.map(|(start, _, _)| start)]
        .into_iter()
        .flatten()
        .min()
        .unwrap_or(text.len());
    let head = &text[..cut];
    let words: Vec<&str> = head.split_whitespace().collect();

    let verb = words.iter().position(|word| is_send_verb(word))?;
    let is_mail = words.iter().any(|word| is_mail_word(word)) || matches!(words[verb], "email" | "mail");
    if !is_mail && !words.iter().any(|word| is_file_word(word)) {
        return None;
    }

    let subject = subject_marker.map(|marker| segment(&text, marker, body_marker));
    let body_is_instruction = body_marker.is_some_and(|(_, _, marker)| INSTRUCTION_MARKERS.contains(&marker));
    let body = body_marker.filter(|_| !body_is_instruction).map(|marker| segment(&text, marker, subject_marker));
    let instruction = body_marker.filter(|_| body_is_instruction).map(|marker| segment(&text, marker, subject_marker));

    let to = words.iter().rposition(|word| *word == "a" || *word == "to");
    let recipient_start = match to {
        Some(index) if index > verb && index + 1 < words.len() => index + 1,
        _ if !is_mail => return None,
        _ => {
            return Some(MailRequest {
                recipient: String::new(),
                subject,
                body,
                instruction,
                ..MailRequest::default()
            });
        }
    };
    let after = &words[recipient_start..];
    let mut recipient_words: Vec<&str> = Vec::new();
    if has_address(after) || is_spelled_email(after) {
        recipient_words.extend(after.iter().copied());
    } else {
        for word in after {
            if STOP.contains(word) {
                break;
            }
            recipient_words.push(*word);
        }
    }
    let joined = recipient_words.join(" ");
    let recipient = spoken_email(&joined).unwrap_or_else(|| clean_text(&joined));
    if recipient.is_empty() {
        return None;
    }

    let folder = words.iter().find_map(|word| folder_of(word));
    let file = file_of(&words);

    Some(MailRequest { recipient, file, folder, subject, body, instruction })
}

/// The attachment named in a normalised phrase.
fn file_of(words: &[&str]) -> Option<String> {
    let at = words.iter().position(|word| is_file_word(word))?;
    let skip = [
        "qui",
        "s",
        "appelle",
        "appellent",
        "appelee",
        "appele",
        "nommee",
        "nomme",
        "called",
        "named",
        "la",
        "le",
        "l",
        "the",
        "mon",
        "ma",
        "my",
        "intitule",
        "intitulee",
    ];
    let mut index = at + 1;
    while index < words.len() && skip.contains(&words[index]) {
        index += 1;
    }
    let mut parts: Vec<String> = Vec::new();
    while index < words.len() {
        let word = words[index];
        if word == "point" || word == "dot" {
            if index + 1 < words.len() && EXTENSIONS.contains(&words[index + 1]) {
                if let Some(last) = parts.pop() {
                    parts.push(format!("{last}.{}", words[index + 1]));
                }
                index += 2;
                continue;
            }
        }
        if STOP.contains(&word) {
            break;
        }
        parts.push(clean_text(word));
        index += 1;
    }
    let name = parts.join(" ");
    if name.is_empty() { if words[at] == "pdf" { Some("pdf".to_owned()) } else { None } } else { Some(name) }
}

/// An answer said twice in the same turn counts once: "Paul Dupont Paul Dupont" gives "Paul Dupont".
pub fn collapse_repeat(raw: &str) -> String {
    let words: Vec<&str> = raw.split_whitespace().collect();
    if words.len() < 2 || words.len() % 2 != 0 {
        return raw.to_owned();
    }
    let half = words.len() / 2;
    let first = normalize(&words[..half].join(" "));
    let second = normalize(&words[half..].join(" "));
    if !first.is_empty() && first == second { words[..half].join(" ") } else { raw.to_owned() }
}

/// The names to try in the contacts for a spoken recipient.
pub fn contact_candidates(raw: &str) -> Vec<String> {
    let trimmed = raw.trim_matches(|ch: char| ch.is_whitespace() || ".,;:!?".contains(ch));
    if trimmed.is_empty() {
        return Vec::new();
    }
    let words: Vec<&str> = trimmed.split_whitespace().collect();
    let stop = [
        "le", "la", "les", "l", "de", "du", "des", "mon", "ma", "mes", "ami", "amie", "pote", "c", "est", "il", "elle",
        "s", "appelle", "the", "my", "friend", "is", "name", "his", "her", "a", "et", "and",
    ];
    let mut out = vec![trimmed.to_owned()];
    let capitals: Vec<&str> = words
        .iter()
        .copied()
        .filter(|word| word.chars().next().is_some_and(char::is_uppercase) && !stop.contains(&normalize(word).as_str()))
        .collect();
    if !capitals.is_empty() {
        out.push(capitals.join(" "));
    }
    for word in words.iter().rev() {
        if word.chars().count() >= 2 && !stop.contains(&normalize(word).as_str()) {
            out.push((*word).to_owned());
        }
    }
    let mut seen: Vec<String> = Vec::new();
    out.retain(|candidate| {
        let key = candidate.to_lowercase();
        if seen.contains(&key) {
            false
        } else {
            seen.push(key);
            true
        }
    });
    out
}

/// The recipient a guided answer gives.
pub fn recipient_answer(raw: &str) -> String {
    let text = strip_lead(
        raw,
        &[
            "envoie le a",
            "envoie-le a",
            "envoie la a",
            "envoie-la a",
            "send it to",
            "it s for",
            "il s appelle",
            "elle s appelle",
            "s appelle",
            "son nom c est",
            "son nom est",
            "son mail c est",
            "mon ami",
            "mon amie",
            "his name is",
            "her name is",
            "c est",
            "c est pour",
            "to",
            "a",
            "pour",
            "for",
        ],
    );
    let cleaned = clean_text(&text);
    spoken_email(&cleaned).unwrap_or(cleaned)
}

/// The subject a guided answer gives; nothing for "no subject".
pub fn subject_answer(raw: &str) -> String {
    let text = normalize(raw);
    if ["pas d objet", "aucun objet", "sans objet", "no subject", "none", "rien", "nothing"].contains(&text.as_str()) {
        return String::new();
    }
    clean_text(&strip_lead(
        raw,
        &[
            "l objet c est",
            "l objet est",
            "l objet",
            "objet",
            "en objet",
            "the subject is",
            "subject is",
            "subject",
            "c est",
            "it s",
            "mets",
            "put",
            "write",
        ],
    ))
}

/// The text of a guided answer, or what the mail should say.
pub fn body_answer(raw: &str) -> (Option<String>, Option<String>) {
    let literal = strip_lead(
        raw,
        &[
            "mot pour mot",
            "texte exact",
            "le texte exact c est",
            "ecris exactement",
            "exactement",
            "word for word",
            "verbatim",
            "exactly",
            "write exactly",
            "the exact text is",
        ],
    );
    if literal.chars().count() < raw.trim().chars().count() {
        return (Some(clean_text(&literal)), None);
    }
    let what = instruction_text(raw);
    (None, Some(if what.is_empty() { raw.trim().to_owned() } else { what }))
}

/// What the mail should say, without the way it was asked.
pub fn instruction_text(raw: &str) -> String {
    clean_text(&strip_lead(
        raw,
        &[
            "il faut lui dire que",
            "il faut dire que",
            "faut lui dire que",
            "faut dire que",
            "faut lui dire",
            "faut dire",
            "il faut dire",
            "ecris lui un message pour lui dire que",
            "ecris lui un message pour lui dire",
            "ecris lui pour lui dire que",
            "ecris lui pour lui dire",
            "ecris lui que",
            "ecris lui",
            "ecris un message pour lui dire que",
            "ecris un message pour lui dire",
            "ecris que",
            "ecris",
            "redige lui",
            "redige",
            "dis lui que",
            "dis lui",
            "dites lui que",
            "pour lui dire que",
            "pour lui dire",
            "pour dire que",
            "dire que",
            "que",
            "previens la que",
            "previens le que",
            "le message c est",
            "le message",
            "c est",
            "write her that",
            "write him that",
            "write them that",
            "write that",
            "write",
            "tell her that",
            "tell him that",
            "tell them that",
            "tell her",
            "tell him",
            "tell them",
            "say that",
            "say",
            "let her know that",
            "let him know that",
            "let them know that",
            "draft",
            "the message is",
            "that",
        ],
    ))
}

/// The attachment a guided answer names; nothing for "no".
pub fn attachment_answer(raw: &str) -> Option<String> {
    if ["non", "no", "aucun", "none", "rien", "nothing"].contains(&normalize(raw).as_str()) {
        return None;
    }
    let mut text = strip_lead(
        raw,
        &[
            "oui",
            "ouais",
            "yes",
            "yeah",
            "c est",
            "it s",
            "le fichier qui s appelle",
            "l image qui s appelle",
            "le fichier",
            "l image",
            "la photo",
            "the file called",
            "the image called",
            "the file",
            "the image",
            "attach",
            "joins",
            "joint",
        ],
    );
    text = text.trim_matches(|ch: char| " ,;:!?".contains(ch)).to_owned();
    if text.ends_with('.') && !text[..text.len() - 1].contains('.') {
        text.pop();
    }
    for extension in EXTENSIONS {
        for (spoken, symbol) in [(" point ", "."), (" dot ", ".")] {
            text = text.replace(&format!("{spoken}{extension}"), &format!("{symbol}{extension}"));
            text = text.replace(&format!("{spoken}{extension}."), &format!("{symbol}{extension}"));
        }
    }
    if text.is_empty() { None } else { Some(text) }
}

/// Whether a text reads as French, so the mail is written in French too.
pub fn looks_french(text: &str) -> bool {
    let french = [
        "le", "la", "les", "l", "que", "qu", "est", "sont", "de", "des", "du", "pour", "je", "tu", "il", "elle",
        "nous", "vous", "un", "une", "et", "a", "au", "avec", "pas", "prete", "pret", "merci", "demain", "hier",
        "bien", "c", "ce", "sa", "son", "ton", "ta", "mon", "ma",
    ];
    let english = [
        "the",
        "is",
        "are",
        "that",
        "to",
        "of",
        "for",
        "i",
        "you",
        "he",
        "she",
        "we",
        "and",
        "with",
        "not",
        "ready",
        "thanks",
        "thank",
        "tomorrow",
        "yesterday",
        "it",
        "my",
        "your",
    ];
    let words: Vec<String> = normalize(text).split_whitespace().map(str::to_owned).collect();
    let french_hits = words.iter().filter(|word| french.contains(&word.as_str())).count();
    let english_hits = words.iter().filter(|word| english.contains(&word.as_str())).count();
    french_hits > english_hits
}

/// A plain mail written from the instruction when no model can write it.
pub fn simple_mail(instruction: &str) -> String {
    let text = instruction_text(instruction);
    let Some(first) = text.chars().next() else { return instruction.to_owned() };
    let mut body: String = first.to_uppercase().collect::<String>() + &text[first.len_utf8()..];
    if !body.ends_with('.') && !body.ends_with('!') && !body.ends_with('?') {
        body.push('.');
    }
    if looks_french(instruction) {
        format!("Bonjour,\n\n{body}\n\nBonne journee !")
    } else {
        format!("Hi,\n\n{body}\n\nBest,")
    }
}

/// Summary rows for the card.
pub fn summary(request: &MailRequest) -> Vec<(&'static str, String)> {
    vec![
        ("to", request.recipient.clone()),
        ("file", request.file.clone().unwrap_or_default()),
        ("folder", request.folder.unwrap_or("").to_owned()),
        ("subject", request.subject.clone().unwrap_or_default()),
        ("body", if request.body.is_some() { "dictated".to_owned() } else { "written".to_owned() }),
    ]
}

/// The state the card reads.
pub fn view(request: &MailRequest) -> Value {
    json!({
        "recipient": request.recipient,
        "file": request.file,
        "folder": request.folder,
        "subject": request.subject,
        "body": request.body,
        "instruction": request.instruction,
        "guided": request.recipient.is_empty(),
        "attach": request.file.is_some(),
        "line": if request.recipient.is_empty() {
            "Who?".to_owned()
        } else {
            format!("{} · {}", request.recipient, request.file.as_deref().unwrap_or("no file"))
        },
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn constants() {
        assert_eq!(SEND_VERBS.len(), 15);
        assert_eq!(MAIL_WORDS.len(), 6);
        assert_eq!(FILE_WORDS.len(), 10);
        assert_eq!(SUBJECT_MARKERS.len(), 10);
        assert_eq!(BODY_MARKERS.len(), 19);
        assert_eq!(INSTRUCTION_MARKERS.len(), 10);
        assert_eq!(FOLDERS.len(), 9);
        assert_eq!(EXTENSIONS.len(), 11);
    }

    #[test]
    fn the_words() {
        assert!(is_send_verb("envoie"));
        assert!(is_send_verb("send"));
        assert!(!is_send_verb("ouvre"));
        assert!(is_mail_word("courriel"));
        assert!(!is_mail_word("fichier"));
        assert!(is_file_word("pdf"));
        assert!(!is_file_word("mail"));
        assert_eq!(folder_of("telechargements"), Some("downloads"));
        assert_eq!(folder_of("bureau"), Some("desktop"));
        assert_eq!(folder_of("images"), Some("pictures"));
        assert_eq!(folder_of("nope"), None);
    }

    #[test]
    fn an_address_said_out_loud() {
        assert_eq!(spoken_email("tana arobase gmail point com").as_deref(), Some("tana@gmail.com"));
        assert_eq!(spoken_email("tana at gmail dot com").as_deref(), Some("tana@gmail.com"));
        assert_eq!(spoken_email("tana@gmail.com.").as_deref(), Some("tana@gmail.com"));
        assert_eq!(spoken_email("jean.luc+travail arobase mail point fr").as_deref(), Some("jean.luc+travail@mail.fr"));
        // not an address
        assert_eq!(spoken_email("tana"), None);
        assert_eq!(spoken_email("tana arobase gmail"), None);
        assert_eq!(spoken_email("tana arobase gmail point c"), None);
        assert_eq!(spoken_email("@gmail.com"), None);
        assert!(is_spelled_email(&["tana", "arobase", "gmail"]));
        assert!(is_spelled_email(&["tana", "at", "gmail", "dot", "com"]));
        assert!(!is_spelled_email(&["tana", "gmail"]));
    }

    #[test]
    fn the_markers() {
        let text = "envoie un mail a tana en objet voila en description regarde";
        let subject = first_marker(text, &SUBJECT_MARKERS).unwrap();
        assert_eq!(subject.2, "en objet");
        let body = first_marker(text, &BODY_MARKERS).unwrap();
        assert_eq!(body.2, "en description");
        assert!(body.0 > subject.0);
        // whole words only: "objection" is not "objet"
        assert!(first_marker("une objection", &SUBJECT_MARKERS).is_none());
        assert!(first_marker("", &SUBJECT_MARKERS).is_none());
    }

    #[test]
    fn a_mail_with_a_recipient() {
        let request = mail("envoie un mail a tana en objet voila en description regarde").unwrap();
        assert_eq!(request.recipient, "tana");
        assert_eq!(request.subject.as_deref(), Some("voila"));
        assert_eq!(request.body.as_deref(), Some("regarde"));
        assert!(request.instruction.is_none());
        // an address is taken as it is
        let request = mail("send an email to tana@gmail.com").unwrap();
        assert_eq!(request.recipient, "tana@gmail.com");
        assert!(!request.recipient.is_empty());
    }

    #[test]
    fn a_mail_without_a_recipient_asks_for_one() {
        let request = mail("write an email").unwrap();
        assert!(request.recipient.is_empty());
        assert!(request.subject.is_none());
        // something that is neither a mail nor a file is not a request
        assert!(mail("ouvre le navigateur").is_none());
        assert!(mail("").is_none());
    }

    #[test]
    fn the_file_and_the_folder() {
        let request = mail("send the file invoice from downloads to tana").unwrap();
        assert_eq!(request.recipient, "tana");
        assert_eq!(request.folder, Some("downloads"));
        // "point png" closes the extension
        let request = mail("envoie le fichier goku point png a tana").unwrap();
        assert_eq!(request.file.as_deref(), Some("goku.png"));
        // a bare "pdf" is the file itself
        let request = mail("envoie le pdf a tana").unwrap();
        assert_eq!(request.file.as_deref(), Some("pdf"));
        // an image with no name is not an attachment
        let request = mail("envoie un mail a tana").unwrap();
        assert!(request.file.is_none());
    }

    #[test]
    fn an_instruction_is_not_the_body() {
        let request = mail("write an email to tana saying that the image is ready").unwrap();
        assert_eq!(request.recipient, "tana");
        assert!(request.body.is_none());
        assert_eq!(request.instruction.as_deref(), Some("the image is ready"));
    }

    #[test]
    fn the_leads() {
        assert_eq!(strip_lead("  c'est Tana", &["c est"]), "Tana");
        assert_eq!(strip_lead("l'objet c'est Voila", &["l objet", "c est"]), "Voila");
        // a lead only goes at the start, whole word
        assert_eq!(strip_lead("le Tana", &["le"]), "Tana");
        assert_eq!(strip_lead("Tana le", &["le"]), "Tana le");
        // "l'image" normalises to two words, and is still cut in one piece
        assert_eq!(strip_lead("l'image qui s'appelle", &["l image"]), "qui s'appelle");
    }

    #[test]
    fn the_guided_answers() {
        assert_eq!(recipient_answer("c'est Tana"), "Tana");
        assert_eq!(recipient_answer("tana arobase gmail point com"), "tana@gmail.com");
        assert_eq!(subject_answer("l'objet c'est Voila"), "Voila");
        assert_eq!(subject_answer("pas d'objet"), "");
        // the text as dictated
        let (body, instruction) = body_answer("mot pour mot bonjour");
        assert_eq!(body.as_deref(), Some("bonjour"));
        assert!(instruction.is_none());
        // or what the mail should say
        let (body, instruction) = body_answer("dis-lui que l'image est prete");
        assert!(body.is_none());
        assert_eq!(instruction.as_deref(), Some("l'image est prete"));
        assert_eq!(instruction_text("ecris-lui que c est pret"), "c est pret");
        assert_eq!(attachment_answer("oui, Goku.png"), Some("Goku.png".to_owned()));
        assert_eq!(attachment_answer("goku point png"), Some("goku.png".to_owned()));
        assert_eq!(attachment_answer("non"), None);
    }

    #[test]
    fn the_smaller_helpers() {
        assert_eq!(collapse_repeat("Paul Dupont Paul Dupont"), "Paul Dupont");
        assert_eq!(collapse_repeat("Paul Dupont"), "Paul Dupont");
        let candidates = contact_candidates("le pote Enzo");
        assert!(candidates.contains(&"Enzo".to_owned()));
        assert_eq!(candidates.len(), 2);
        assert!(looks_french("l'image est prete"));
        assert!(!looks_french("the image is ready"));
        assert_eq!(simple_mail("l'image est prete"), "Bonjour,\n\nL'image est prete.\n\nBonne journee !");
        assert!(simple_mail("the image is ready").starts_with("Hi,\n\nThe image is ready."));
    }

    #[test]
    fn the_summary_and_the_view() {
        let request = MailRequest {
            recipient: "tana".to_owned(),
            file: None,
            folder: None,
            subject: None,
            body: None,
            instruction: None,
        };
        assert_eq!(summary(&request).len(), 5);
        assert_eq!(summary(&request)[0].1, "tana");
        let view = view(&request);
        assert_eq!(view["recipient"], "tana");
        assert_eq!(view["guided"], false);
        assert_eq!(view["attach"], false);
    }
}
