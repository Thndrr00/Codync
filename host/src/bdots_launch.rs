#![allow(dead_code, clippy::pedantic, clippy::style, clippy::perf)]

//! Pure helpers ported from coucou's `windows/src/core/launch.ts`: project folders and the island's
//! drop-target list. Only `botInsights` calls this.

use serde_json::{Value, json};

/// Maximum number of remembered projects (MAX_PROJECTS).
pub const MAX_PROJECTS: usize = 10;

/// Maximum number of session drop targets (MAX_DROP_TARGETS).
pub const MAX_DROP_TARGETS: usize = 3;

/// Geometry of the drop list (DROP_LIST).
pub const DROP_LIST: (i64, i64, i64, i64, i64, i64) = (608, 150, 14, 22, 5, 104);

/// Slack around a drop row, in island points.
pub const DROP_SLACK: i64 = 4;

/// Gap between the drop list and the card text (DROP_TEXT_RIGHT_WITH_LIST).
pub const DROP_TEXT_RIGHT_WITH_LIST: i64 = DROP_LIST.0 - DROP_LIST.1 - 12;

/// Trim trailing separators, except for a Windows drive root (normalizeFolder).
pub fn normalize_folder(path: &str) -> String {
    let mut value = path.trim().to_owned();
    while value.len() > 1 && value.ends_with(['/', '\\']) && !is_drive_root(&value) {
        value.pop();
    }
    value
}

/// Whether a path is a drive root such as `C:` or `C:\`.
pub fn is_drive_root(path: &str) -> bool {
    let bytes = path.as_bytes();
    bytes.len() >= 2
        && bytes[0].is_ascii_alphabetic()
        && bytes[1] == b':'
        && (bytes.len() == 2 || (bytes[2] == b'\\' && bytes.len() == 3))
}

/// Whether a path is a filesystem root or a home folder (isRootOrHome).
pub fn is_root_or_home(path: &str) -> bool {
    let value = normalize_folder(path);
    if value == "/" || value == "/root" || is_drive_root(&value) {
        return true;
    }
    let lower = value.to_ascii_lowercase();
    let unix_home = value.starts_with("/home/") || value.starts_with("/Users/");
    let windows_home = lower.starts_with("c:\\users\\") && lower.matches('\\').count() == 2;
    unix_home && value.matches('/').count() == 2 || windows_home
}

/// Whether a path is absolute.
pub fn is_absolute(path: &str) -> bool {
    path.starts_with('/') || path.starts_with("\\\\") || is_drive_root(path) || {
        let bytes = path.as_bytes();
        bytes.len() > 2 && bytes[0].is_ascii_alphabetic() && bytes[1] == b':' && bytes[2] == b'\\'
    }
}

/// Add a folder to the front of a list without duplicates (rememberProject).
pub fn remember_project(folder: &str, list: &[String], windows: bool, max: usize) -> Vec<String> {
    let path = normalize_folder(folder);
    if path.is_empty() || !is_absolute(&path) || is_root_or_home(&path) {
        return list.to_vec();
    }
    let same = |value: &str| {
        if windows { value.eq_ignore_ascii_case(&path) } else { value == path }
    };
    let mut out = vec![path];
    out.extend(list.iter().filter(|value| !same(value)).cloned());
    out.truncate(max);
    out
}

/// The name shown for a project: its last folder (projectName).
pub fn project_name(path: &str) -> String {
    let value = normalize_folder(path);
    value.split(['/', '\\']).filter(|part| !part.is_empty()).last().unwrap_or(value.as_str()).to_owned()
}

/// Sessions that can be dropped into a bot (dropTargets).
pub fn drop_targets(tasks: &[Value]) -> Vec<Value> {
    tasks
        .iter()
        .filter(|task| {
            task["sessionId"].as_str().is_some_and(|id| !id.is_empty()) && task["id"].as_str() != Some("desktop")
        })
        .take(MAX_DROP_TARGETS)
        .cloned()
        .collect()
}

/// A rectangle of the drop list (Rect).
fn rect(x: i64, y: i64, w: i64, h: i64) -> Value {
    json!({"x": x, "y": y, "w": w, "h": h})
}

/// Geometry of the drop list for `count` rows (dropTargetsLayout).
pub fn drop_targets_layout(count: usize) -> Value {
    let n = count.min(MAX_DROP_TARGETS);
    let (right, width, title_h, row_h, gap, centre_y) = DROP_LIST;
    let height = title_h + n as i64 * (gap + row_h);
    let top = (centre_y as f64 - height as f64 / 2.0).round() as i64;
    let x = right - width;
    let rows = (0..n)
        .map(|index| rect(x, top + title_h + gap + index as i64 * (row_h + gap), width, row_h))
        .collect::<Vec<_>>();
    json!({"title": rect(x, top, width, title_h), "rows": rows})
}

/// The row under a point, with four points of slack (dropTargetAt).
pub fn drop_target_at(x: i64, y: i64, count: usize) -> Option<usize> {
    let rows = drop_targets_layout(count)["rows"].as_array()?.clone();
    rows.iter().position(|row| {
        let left = row["x"].as_i64().unwrap_or(0);
        let top = row["y"].as_i64().unwrap_or(0);
        let width = row["w"].as_i64().unwrap_or(0);
        let height = row["h"].as_i64().unwrap_or(0);
        x >= left - DROP_SLACK
            && x <= left + width + DROP_SLACK
            && y >= top - DROP_SLACK
            && y <= top + height + DROP_SLACK
    })
}

/// Where the drop card's text stops so it never runs under the list.
pub fn drop_text_right(with_list: bool) -> i64 {
    if with_list { DROP_TEXT_RIGHT_WITH_LIST } else { DROP_LIST.0 }
}

/// Number of folder segments in a path.
pub fn folder_depth(path: &str) -> usize {
    normalize_folder(path).split(['/', '\\']).filter(|part| !part.is_empty()).count()
}

/// Whether a path lives below a home folder.
pub fn is_in_home(path: &str) -> bool {
    let value = normalize_folder(path);
    value.starts_with("/home/") || value.starts_with("/Users/") || value.to_ascii_lowercase().starts_with("c:\\users\\")
}

/// Height of the drop list for `count` rows.
pub fn drop_list_height(count: usize) -> i64 {
    let n = count.min(MAX_DROP_TARGETS) as i64;
    DROP_LIST.2 + n * (DROP_LIST.4 + DROP_LIST.3)
}

/// Width of the drop list.
pub fn drop_list_width() -> i64 {
    DROP_LIST.1
}

/// One line describing a project (projectLine).
pub fn project_line(path: &str, sessions: usize) -> String {
    format!("{} · {}", project_name(path), count_label(sessions))
}

/// Compact count label, reusing the shared formatter.
pub fn count_label(n: usize) -> String {
    crate::bdots_desk::compact_count(n as u64)
}

/// Summary rows for the card.
pub fn summary(projects: usize, targets: usize, max: usize, windows: bool) -> Vec<(&'static str, String)> {
    vec![
        ("projects", count_label(projects)),
        ("targets", count_label(targets)),
        ("max", count_label(max)),
        ("windows", if windows { "yes" } else { "no" }.to_owned()),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn constants_and_paths() {
        assert_eq!(MAX_PROJECTS, 10);
        assert_eq!(MAX_DROP_TARGETS, 3);
        assert_eq!(DROP_LIST, (608, 150, 14, 22, 5, 104));
        assert_eq!(DROP_SLACK, 4);
        assert_eq!(DROP_TEXT_RIGHT_WITH_LIST, 446);
        assert_eq!(normalize_folder("/home/me/proj/"), "/home/me/proj");
        assert_eq!(normalize_folder("C:\\"), "C:\\");
        assert!(is_drive_root("C:"));
        assert!(is_root_or_home("/"));
        assert!(is_root_or_home("/home/me"));
        assert!(is_root_or_home("C:\\Users\\me"));
        assert!(!is_root_or_home("/home/me/proj"));
        assert!(is_absolute("/home/me"));
        assert!(is_absolute("C:\\proj"));
        assert!(!is_absolute("proj"));
        assert_eq!(folder_depth("/home/me/proj"), 3);
        assert!(is_in_home("/home/me/proj"));
        assert!(!is_in_home("/opt/proj"));
        assert_eq!(drop_list_height(2), 14 + 2 * 27);
        assert_eq!(drop_list_width(), 150);
    }

    #[test]
    fn remembering() {
        let list = vec!["/a/b".to_owned(), "/c/d".to_owned()];
        let next = remember_project("/a/b", &list, false, MAX_PROJECTS);
        assert_eq!(next.len(), 2);
        assert_eq!(next[0], "/a/b");
        let ignored = remember_project("/home/me", &list, false, MAX_PROJECTS);
        assert_eq!(ignored, list);
        let windows = remember_project("C:\\PROJ", &["c:\\proj".to_owned()], true, MAX_PROJECTS);
        assert_eq!(windows.len(), 1);
        assert_eq!(project_name("/home/me/proj"), "proj");
        assert_eq!(project_name("C:\\a\\b"), "b");
    }

    #[test]
    fn drop_targets_and_layout() {
        let tasks = vec![
            json!({"id":"a","sessionId":"s1"}),
            json!({"id":"desktop","sessionId":"s2"}),
            json!({"id":"b"}),
            json!({"id":"c","sessionId":"s3"}),
        ];
        let targets = drop_targets(&tasks);
        assert_eq!(targets.len(), 2);
        let layout = drop_targets_layout(2);
        assert_eq!(layout["rows"].as_array().map_or(0, Vec::len), 2);
        assert_eq!(layout["title"]["w"], 150);
        assert_eq!(drop_targets_layout(9)["rows"].as_array().map_or(0, Vec::len), MAX_DROP_TARGETS);
        let row = &layout["rows"][0];
        let x = row["x"].as_i64().unwrap_or(0);
        let y = row["y"].as_i64().unwrap_or(0);
        assert_eq!(drop_target_at(x, y, 2), Some(0));
        assert_eq!(drop_target_at(0, 0, 2), None);
        assert_eq!(drop_text_right(true), 446);
        assert_eq!(drop_text_right(false), 608);
    }

    #[test]
    fn presentation() {
        assert!(project_line("/a/proj", 3).contains("proj"));
        assert_eq!(count_label(1500), "1.5K");
        assert_eq!(summary(10, 3, 10, true).len(), 4);
    }
}
