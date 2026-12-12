#![allow(dead_code, clippy::pedantic, clippy::style, clippy::perf)]

//! Pure helpers ported from agentes-chat's `apps/mobile/src/features/wiki/logic.ts` (Apache 2.0): the wiki on the
//! phone — the home's parts (pinned, recently edited, folders and the pages at the root), a folder's own screen, the
//! search, the editor's page suggestions, a page's text split into runs with its `[[links]]`, the route slug, the
//! folders in use, the remembered recents and "continue reading".
//!
//! A folder counts every page under it, at any depth. Pinned pages come by title; recents only when the wiki has more
//! pages than the home shows. A search needs every typed word, accents aside, and titles that match come first. An
//! embed (`![[foto.png]]`) stays as its name in italics. Only `botInsights` uses this.
//!
//! `bdots_entity_resolve` folds accents; `bdots_app_links` decodes the route's percent escapes.

use std::collections::BTreeMap;

use serde_json::{Value, json};

/// Pages under "recently edited" on the home.
pub const RECENT_COUNT: usize = 5;

/// How many pages "continue reading" shows.
pub const CONTINUE_COUNT: usize = 3;

/// How many suggestions the editor offers.
pub const SUGGEST_LIMIT: usize = 5;

/// How many recents this phone remembers per workspace.
const RECENT_KEPT: usize = 12;

/// A page as the lists read it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Page {
    pub slug: String,
    pub title: String,
    /// A folder path (`Guia/Sub`), or empty at the root.
    pub folder: String,
    pub tags: Vec<String>,
    pub pinned: bool,
    pub updated_at: i64,
    pub excerpt: Option<String>,
}

/// A folder of the tree, with what lives under it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Folder {
    pub name: String,
    pub path: String,
    pub pages: Vec<Page>,
    pub folders: Vec<Folder>,
}

/// A folder as the home lists it, with how many pages it holds at any depth.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FolderRef {
    pub name: String,
    pub path: String,
    pub count: usize,
}

/// The home, or a folder's screen.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Home {
    pub pinned: Vec<Page>,
    pub recent: Vec<Page>,
    pub folders: Vec<FolderRef>,
    pub pages: Vec<Page>,
}

/// A run of a line: plain words, or a `[[link]]` with its target and label.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Run {
    Text(String),
    Link { title: String, label: String },
}

/// A page's title order, the way the list shows it.
fn by_title(left: &Page, right: &Page) -> std::cmp::Ordering {
    left.title.to_lowercase().cmp(&right.title.to_lowercase())
}

/// Pages in a folder and in every folder under it.
pub fn count_of(folder: &Folder) -> usize {
    folder.pages.len() + folder.folders.iter().map(count_of).sum::<usize>()
}

/// A page placed under its folder's path.
fn insert_page(folder: &mut Folder, parts: &[&str], page: &Page) {
    match parts.split_first() {
        Some((first, rest)) => {
            let position = match folder.folders.iter().position(|child| child.name == *first) {
                Some(position) => position,
                None => {
                    let path =
                        if folder.path.is_empty() { (*first).to_owned() } else { format!("{}/{}", folder.path, first) };
                    folder.folders.push(Folder {
                        name: (*first).to_owned(),
                        path,
                        pages: Vec::new(),
                        folders: Vec::new(),
                    });
                    folder.folders.len() - 1
                }
            };
            insert_page(&mut folder.folders[position], rest, page);
        }
        None => folder.pages.push(page.clone()),
    }
}

/// The wiki's folder tree.
pub fn wiki_tree(pages: &[Page]) -> Folder {
    let mut root = Folder::default();
    for page in pages {
        let parts: Vec<&str> = page.folder.split('/').filter(|part| !part.is_empty()).collect();
        insert_page(&mut root, &parts, page);
    }
    root
}

/// A folder of the tree by its path ("" = the root), or none when no page lives there.
pub fn folder_at(pages: &[Page], path: &str) -> Option<Folder> {
    let tree = wiki_tree(pages);
    let mut current = &tree;
    for part in path.split('/').filter(|part| !part.is_empty()) {
        current = current.folders.iter().find(|folder| folder.name == part)?;
    }
    Some(current.clone())
}

/// The home, or a folder's screen (`folder`): its folders with how many pages each holds, then its pages.
pub fn wiki_home(pages: &[Page], folder: &str) -> Option<Home> {
    let node = folder_at(pages, folder)?;
    let top = folder.is_empty();
    let mut pinned: Vec<Page> =
        if top { pages.iter().filter(|page| page.pinned).cloned().collect() } else { Vec::new() };
    pinned.sort_by(by_title);
    let recent = if top && pages.len() > RECENT_COUNT {
        let mut sorted = pages.to_vec();
        sorted.sort_by(|left, right| right.updated_at.cmp(&left.updated_at));
        sorted.truncate(RECENT_COUNT);
        sorted
    } else {
        Vec::new()
    };
    Some(Home {
        pinned,
        recent,
        folders: node
            .folders
            .iter()
            .map(|child| FolderRef { name: child.name.clone(), path: child.path.clone(), count: count_of(child) })
            .collect(),
        pages: node.pages,
    })
}

/// Pages whose title, folder, tags or opening text have every typed word (case and accents ignored).
pub fn search_wiki(pages: &[Page], query: &str) -> Vec<Page> {
    let folded = crate::bdots_entity_resolve::normalise(query).to_lowercase();
    let words: Vec<&str> = folded.split_whitespace().collect();
    if words.is_empty() {
        return Vec::new();
    }
    let title_hit = |page: &Page| {
        let title = crate::bdots_entity_resolve::normalise(&page.title).to_lowercase();
        words.iter().all(|word| title.contains(word))
    };
    let mut hits: Vec<Page> = pages
        .iter()
        .filter(|page| {
            let haystack = crate::bdots_entity_resolve::normalise(&format!(
                "{} {} {} {}",
                page.title,
                page.folder,
                page.tags.join(" "),
                page.excerpt.clone().unwrap_or_default()
            ))
            .to_lowercase();
            words.iter().all(|word| haystack.contains(word))
        })
        .cloned()
        .collect();
    hits.sort_by(|left, right| title_hit(right).cmp(&title_hit(left)).then_with(|| by_title(left, right)));
    hits
}

/// Pages whose title starts with (then contains) the query, for the editor's suggestions.
pub fn suggest_pages(pages: &[Page], query: &str, limit: usize) -> Vec<Page> {
    let folded = crate::bdots_entity_resolve::normalise(query.trim()).to_lowercase();
    let title = |page: &Page| crate::bdots_entity_resolve::normalise(&page.title).to_lowercase();
    let mut starts: Vec<Page> = pages.iter().filter(|page| title(page).starts_with(&folded)).cloned().collect();
    let mut has: Vec<Page> = if folded.is_empty() {
        Vec::new()
    } else {
        pages
            .iter()
            .filter(|page| !title(page).starts_with(&folded) && title(page).contains(&folded))
            .cloned()
            .collect()
    };
    starts.sort_by(by_title);
    has.sort_by(by_title);
    starts.into_iter().chain(has).take(limit).collect()
}

/// A link's target and label, from what sits between `[[` and `]]`.
pub fn wiki_token(inner: &str) -> (String, String) {
    let inner = inner.trim();
    match inner.split_once('|') {
        Some((title, label)) => (title.trim().to_owned(), label.trim().to_owned()),
        None => (inner.to_owned(), inner.to_owned()),
    }
}

/// A line's `[[links]]` apart from its words; an embed (`![[foto.png]]`) stays as its name, in italics.
pub fn doc_runs(text: &str) -> Vec<Run> {
    let mut out = Vec::new();
    let mut at = 0;
    while let Some(found) = text[at..].find("[[") {
        let start = at + found;
        let Some(closing) = text[start + 2..].find("]]") else {
            break;
        };
        let close = start + 2 + closing;
        let inner = &text[start + 2..close];
        if inner.contains('[') || inner.contains(']') || inner.contains('\n') {
            // not a token: keep the brackets as words
            out.push(Run::Text(text[at..start + 2].to_owned()));
            at = start + 2;
            continue;
        }
        let embed = start > 0 && text.as_bytes()[start - 1] == b'!';
        let words_end = if embed { start - 1 } else { start };
        if words_end > at {
            out.push(Run::Text(text[at..words_end].to_owned()));
        }
        let (title, label) = wiki_token(inner);
        if embed {
            out.push(Run::Text(format!("_{label}_")));
        } else {
            let shown = if label == title { title.split('#').next().unwrap_or("").trim().to_owned() } else { label };
            out.push(Run::Link { title, label: shown });
        }
        at = close + 2;
    }
    if at < text.len() {
        out.push(Run::Text(text[at..].to_owned()));
    }
    out
}

/// Whether a link or the route is a URL key: letters, digits, dots, dashes and slashes.
pub fn is_wiki_slug(value: &str) -> bool {
    let count = value.chars().count();
    (1..=300).contains(&count) && value.chars().all(|ch| ch.is_alphanumeric() || matches!(ch, '.' | '/' | '_' | '-'))
}

/// The route's slug, decoded, or none when it isn't one.
pub fn wiki_slug_of(raw: &str) -> Option<String> {
    let slug = crate::bdots_app_links::decode_component(raw);
    is_wiki_slug(&slug).then_some(slug)
}

/// The page's folders for "new page" and "rename or move": every folder path in use, sorted.
pub fn folders_in(pages: &[Page]) -> Vec<String> {
    let mut out: Vec<String> =
        pages.iter().map(|page| page.folder.clone()).filter(|folder| !folder.is_empty()).collect();
    out.sort();
    out.dedup();
    out
}

/// The remembered recents (workspace id to slugs, newest first), from what storage holds.
pub fn parse_recents(raw: Option<&str>) -> BTreeMap<String, Vec<String>> {
    let Some(raw) = raw else {
        return BTreeMap::new();
    };
    let Ok(Value::Object(by_workspace)) = serde_json::from_str::<Value>(raw) else {
        return BTreeMap::new();
    };
    by_workspace
        .into_iter()
        .map(|(workspace, slugs)| {
            let list = slugs
                .as_array()
                .map(|list| list.iter().filter_map(Value::as_str).map(str::to_owned).collect())
                .unwrap_or_default();
            (workspace, list)
        })
        .collect()
}

/// The recents after opening `slug` in `workspace`: first, once, the oldest let go past what is kept.
pub fn with_recent(
    recents: &BTreeMap<String, Vec<String>>,
    workspace: &str,
    slug: &str,
) -> BTreeMap<String, Vec<String>> {
    let mut out = recents.clone();
    let mut list = vec![slug.to_owned()];
    list.extend(out.get(workspace).into_iter().flatten().filter(|seen| seen.as_str() != slug).cloned());
    list.truncate(RECENT_KEPT);
    out.insert(workspace.to_owned(), list);
    out
}

/// "Continue reading": the pages last opened that still exist, newest first.
pub fn continue_reading(pages: &[Page], slugs: &[String], count: usize) -> Vec<Page> {
    let by_slug: BTreeMap<&str, &Page> = pages.iter().map(|page| (page.slug.as_str(), page)).collect();
    slugs.iter().filter_map(|slug| by_slug.get(slug.as_str()).copied().cloned()).take(count).collect()
}

/// A page's text without its first heading when that heading is only the title again.
pub fn without_title_heading(body: &str, title: &str) -> String {
    let mut lines: Vec<String> = body.split('\n').map(str::to_owned).collect();
    let Some(first) = lines.iter().position(|line| !line.trim().is_empty()) else {
        return body.to_owned();
    };
    let trimmed = lines[first].trim();
    let hashes = trimmed.chars().take_while(|ch| *ch == '#').count();
    if !(1..=2).contains(&hashes) {
        return body.to_owned();
    }
    let rest = &trimmed[hashes..];
    if !rest.starts_with(char::is_whitespace) {
        return body.to_owned();
    }
    let heading = rest.trim().trim_end_matches('#').trim();
    if heading.to_lowercase() != title.trim().to_lowercase() {
        return body.to_owned();
    }
    lines[first] = String::new();
    lines.join("\n")
}

/// The state the card reads.
pub fn view() -> Value {
    let pages = sample_pages();
    let home = wiki_home(&pages, "").unwrap_or_default();
    let folder = wiki_home(&pages, "Guía").unwrap_or_default();
    let search = search_wiki(&pages, "guia");
    let suggested = suggest_pages(&pages, "u", SUGGEST_LIMIT);
    let runs = doc_runs("Hola [[Guía/Intro|la guía]] y ![[foto.png]]");
    let token = wiki_token("Guía/Intro|la guía");
    let recents = with_recent(&parse_recents(Some(r#"{"org1":["notas","guia/intro"]}"#)), "org1", "notas");
    let continue_with = continue_reading(&pages, &["notas".to_owned(), "guia/intro".to_owned()], CONTINUE_COUNT);
    let titleless = without_title_heading("# Notas\n\nTexto", "Notas");
    json!({
        "headline": format!("{} pinned · {} folders", home.pinned.len(), home.folders.len()),
        "tone": "accent",
        "icon": "book",
        "home": {
            "pinned": titles(&home.pinned),
            "recent": titles(&home.recent),
            "folders": home.folders.iter().map(|folder| json!({ "name": folder.name, "path": folder.path, "count": folder.count })).collect::<Vec<_>>(),
            "pages": titles(&home.pages),
        },
        "folder": {
            "folders": folder.folders.iter().map(|child| json!({ "name": child.name, "path": child.path, "count": child.count })).collect::<Vec<_>>(),
            "pages": titles(&folder.pages),
        },
        "search": titles(&search),
        "suggest": titles(&suggested),
        "runs": runs.iter().map(|run| match run {
            Run::Text(text) => json!({ "kind": "text", "text": text }),
            Run::Link { title, label } => json!({ "kind": "link", "title": title, "label": label }),
        }).collect::<Vec<_>>(),
        "token": { "title": token.0, "label": token.1 },
        "slug": {
            "ok": is_wiki_slug("Guía/Intro"),
            "bad": is_wiki_slug("a b"),
            "decoded": wiki_slug_of("Gu%C3%ADa%2FIntro"),
            "refused": wiki_slug_of("a b"),
        },
        "folders": folders_in(&pages),
        "recents": recents,
        "continueWith": titles(&continue_with),
        "withoutTitle": titleless,
        "count": count_of(&wiki_tree(&pages)),
        "line": format!("{} pages · {} runs", pages.len(), runs.len()),
        "summary": [
            { "key": "pages", "value": pages.len().to_string() },
            { "key": "folders", "value": home.folders.len().to_string() },
            { "key": "search", "value": search.len().to_string() },
        ],
    })
}

/// The titles of a list of pages, for the card.
fn titles(pages: &[Page]) -> Vec<String> {
    pages.iter().map(|page| page.title.clone()).collect()
}

/// The wiki the card reads.
fn sample_pages() -> Vec<Page> {
    vec![
        Page {
            slug: "guia/intro".to_owned(),
            title: "Introducción".to_owned(),
            folder: "Guía".to_owned(),
            tags: vec!["inicio".to_owned()],
            pinned: true,
            updated_at: 30,
            excerpt: Some("Bienvenida".to_owned()),
        },
        Page {
            slug: "guia/uso".to_owned(),
            title: "Uso".to_owned(),
            folder: "Guía".to_owned(),
            tags: vec!["diario".to_owned()],
            pinned: false,
            updated_at: 20,
            excerpt: None,
        },
        Page {
            slug: "guia/sub/avanzado".to_owned(),
            title: "Avanzado".to_owned(),
            folder: "Guía/Sub".to_owned(),
            tags: Vec::new(),
            pinned: false,
            updated_at: 10,
            excerpt: None,
        },
        Page {
            slug: "notas".to_owned(),
            title: "Notas".to_owned(),
            folder: String::new(),
            tags: vec!["varios".to_owned()],
            pinned: true,
            updated_at: 40,
            excerpt: Some("Ideas".to_owned()),
        },
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    fn page(slug: &str, title: &str, folder: &str, pinned: bool, updated_at: i64) -> Page {
        Page {
            slug: slug.to_owned(),
            title: title.to_owned(),
            folder: folder.to_owned(),
            tags: Vec::new(),
            pinned,
            updated_at,
            excerpt: None,
        }
    }

    fn pages() -> Vec<Page> {
        let mut list = sample_pages();
        list[3].excerpt = Some("Ideas sueltas".to_owned());
        list
    }

    #[test]
    fn the_tree_and_the_home() {
        let list = pages();
        let tree = wiki_tree(&list);
        assert_eq!(tree.pages.len(), 1);
        assert_eq!(tree.folders.len(), 1);
        let guide = folder_at(&list, "Guía").unwrap();
        assert_eq!(guide.pages.len(), 2);
        assert_eq!(guide.folders.len(), 1);
        assert_eq!(count_of(&tree), 4);
        assert_eq!(count_of(&guide), 3);
        // the root: pinned by title, folders with their count, the root's own pages
        let home = wiki_home(&list, "").unwrap();
        assert_eq!(titles(&home.pinned), ["Introducción", "Notas"]);
        assert!(home.recent.is_empty());
        assert_eq!(home.folders, vec![FolderRef { name: "Guía".to_owned(), path: "Guía".to_owned(), count: 3 }]);
        assert_eq!(titles(&home.pages), ["Notas"]);
        // a folder's screen: no pinned, its own folders and pages
        let guide = wiki_home(&list, "Guía").unwrap();
        assert!(guide.pinned.is_empty());
        assert_eq!(guide.folders.len(), 1);
        assert_eq!(guide.folders[0].path, "Guía/Sub");
        assert_eq!(guide.folders[0].count, 1);
        assert_eq!(titles(&guide.pages), ["Introducción", "Uso"]);
        // a path with no pages is none
        assert!(wiki_home(&list, "Nada").is_none());
        assert!(folder_at(&list, "Guía/Nada").is_none());
    }

    #[test]
    fn the_recents_only_when_there_are_many() {
        let mut list = pages();
        for index in 0..4 {
            list.push(page(&format!("n{index}"), &format!("N{index}"), "", false, index));
        }
        // eight pages: the five most recently edited, newest first
        let home = wiki_home(&list, "").unwrap();
        assert_eq!(home.recent.len(), RECENT_COUNT);
        assert_eq!(home.recent[0].title, "Notas");
        assert_eq!(home.recent[1].title, "Introducción");
        // five pages: still hidden
        let five = &list[..5];
        assert!(wiki_home(five, "").unwrap().recent.is_empty());
    }

    #[test]
    fn the_search() {
        let list = pages();
        // every word, accents aside, through the folder
        assert_eq!(titles(&search_wiki(&list, "guia")), ["Avanzado", "Introducción", "Uso"]);
        assert_eq!(titles(&search_wiki(&list, "GUÍA diario")), ["Uso"]);
        // the excerpt counts, and titles that match come first
        let mut list = pages();
        list[3].tags = vec!["uso".to_owned()];
        assert_eq!(titles(&search_wiki(&list, "uso")), ["Uso", "Notas"]);
        assert_eq!(titles(&search_wiki(&list, "   ")), Vec::<String>::new());
        // suggestions: titles that start first, then the ones that contain
        assert_eq!(titles(&suggest_pages(&list, "u", 5)), ["Uso", "Introducción"]);
        assert_eq!(titles(&suggest_pages(&list, "u", 1)), ["Uso"]);
        assert_eq!(suggest_pages(&list, "zzz", 5), Vec::<Page>::new());
    }

    #[test]
    fn the_runs() {
        let runs = doc_runs("Hola [[Guía/Intro|la guía]] y ![[foto.png]]");
        assert_eq!(runs.len(), 4);
        assert_eq!(runs[0], Run::Text("Hola ".to_owned()));
        assert_eq!(runs[1], Run::Link { title: "Guía/Intro".to_owned(), label: "la guía".to_owned() });
        assert_eq!(runs[2], Run::Text(" y ".to_owned()));
        assert_eq!(runs[3], Run::Text("_foto.png_".to_owned()));
        // a link with no label shows the page, without its heading
        assert_eq!(
            doc_runs("Ver [[Guía#Uso]]"),
            vec![Run::Text("Ver ".to_owned()), Run::Link { title: "Guía#Uso".to_owned(), label: "Guía".to_owned() },]
        );
        assert_eq!(wiki_token("A|B"), ("A".to_owned(), "B".to_owned()));
        assert_eq!(wiki_token(" A "), ("A".to_owned(), "A".to_owned()));
        // plain words are one run
        assert_eq!(doc_runs("sin enlaces"), vec![Run::Text("sin enlaces".to_owned())]);
    }

    #[test]
    fn the_slug_and_the_folders() {
        assert!(is_wiki_slug("Guía/Intro"));
        assert!(is_wiki_slug("a.b-c_d"));
        assert!(!is_wiki_slug("a b"));
        assert!(!is_wiki_slug(""));
        assert!(!is_wiki_slug(&"a".repeat(301)));
        assert_eq!(wiki_slug_of("Gu%C3%ADa%2FIntro").as_deref(), Some("Guía/Intro"));
        assert_eq!(wiki_slug_of("a b"), None);
        assert_eq!(folders_in(&pages()), ["Guía", "Guía/Sub"]);
        assert!(folders_in(&[page("x", "X", "", false, 0)]).is_empty());
    }

    #[test]
    fn the_remembered_recents() {
        assert!(parse_recents(None).is_empty());
        assert!(parse_recents(Some("[]")).is_empty());
        assert!(parse_recents(Some("nope")).is_empty());
        let parsed = parse_recents(Some(r#"{"org1":["a",1,"b"],"org2":"x"}"#));
        assert_eq!(parsed["org1"], ["a", "b"]);
        assert!(parsed["org2"].is_empty());
        // opened again: first, once; the rest keep their order
        let after = with_recent(&parsed, "org1", "b");
        assert_eq!(after["org1"], ["b", "a"]);
        // the oldest let go past what is kept
        let many: Vec<String> = (0..RECENT_KEPT).map(|n| format!("s{n}")).collect();
        let full = BTreeMap::from([("org".to_owned(), many)]);
        let kept = with_recent(&full, "org", "new");
        assert_eq!(kept["org"].len(), RECENT_KEPT);
        assert_eq!(kept["org"][0], "new");
        // "continue reading": only pages that still exist, in the remembered order
        let list = pages();
        let reading = continue_reading(
            &list,
            &["notas".to_owned(), "gone".to_owned(), "guia/intro".to_owned(), "guia/uso".to_owned()],
            2,
        );
        assert_eq!(titles(&reading), ["Notas", "Introducción"]);
    }

    #[test]
    fn the_title_heading() {
        // the title again: the line stays, blank, so a task's line number still points at it
        assert_eq!(without_title_heading("# Notas\n\nTexto", "Notas"), "\n\nTexto");
        assert_eq!(without_title_heading("## notas\nTexto", "Notas"), "\nTexto");
        // a different heading, or too deep, stays
        assert_eq!(without_title_heading("# Otra\nTexto", "Notas"), "# Otra\nTexto");
        assert_eq!(without_title_heading("### Notas\nTexto", "Notas"), "### Notas\nTexto");
        // the first line is blank, so the heading is found under it
        assert_eq!(without_title_heading("\n# Notas\nTexto", "Notas"), "\n\nTexto");
        assert_eq!(without_title_heading("", "Notas"), "");
    }

    #[test]
    fn the_state() {
        let state = view();
        assert_eq!(state["home"]["pinned"], json!(["Introducción", "Notas"]));
        assert_eq!(state["home"]["folders"][0]["count"], 3);
        assert_eq!(state["folder"]["pages"], json!(["Introducción", "Uso"]));
        assert_eq!(state["search"].as_array().unwrap().len(), 3);
        assert_eq!(state["suggest"], json!(["Uso", "Introducción"]));
        assert_eq!(state["runs"][1]["kind"], "link");
        assert_eq!(state["token"]["label"], "la guía");
        assert_eq!(state["slug"]["ok"], true);
        assert_eq!(state["slug"]["refused"], null);
        assert_eq!(state["folders"], json!(["Guía", "Guía/Sub"]));
        assert_eq!(state["continueWith"], json!(["Notas", "Introducción"]));
        assert_eq!(state["withoutTitle"], "\n\nTexto");
        assert_eq!(state["count"], 4);
        assert_eq!(state["summary"][0]["key"], "pages");
    }
}
