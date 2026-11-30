//! A two-note merge is serialized with scans/writes and journals both versions in one transaction.
use super::{SCANNING, path_of, put, read, regular};
use crate::LockExt;
use crate::hub::Hub;
use anyhow::{Context, Result, bail};
use codync_mem::files::{self as mf, Author, Cause, Change, MAIN};

pub(in crate::chat::memory) fn merge(
    hub: &Hub,
    layer: Option<&str>,
    source: &str,
    source_hash: &str,
    target: &str,
    target_hash: &str,
) -> Result<()> {
    if source == target || source == MAIN || target == MAIN {
        bail!("Choose two different notes, rather than MEMORY.md.");
    }
    let _one = SCANNING.locked();
    let from = read(layer, source)?.context("The source note is gone.")?;
    let to = read(layer, target)?.context("The destination note is gone.")?;
    if mf::hash(&from) != source_hash || mf::hash(&to) != target_hash {
        bail!("A note changed; reload before merging.");
    }
    let body = from
        .strip_prefix("---\r\n")
        .or_else(|| from.strip_prefix("---\n"))
        .and_then(|rest| rest.split_once("\n---").map(|(_, body)| body.trim_start_matches(['\r', '\n'])))
        .unwrap_or(&from);
    let merged = format!("{}\n\n## Merged from {source}\n{body}\n", to.trim_end());
    mf::check_change(layer, target, Some(&to), &merged, true)?;
    let from_path = path_of(layer, source)?;
    let to_path = path_of(layer, target)?;
    put(&to_path, Some(&merged))?;
    let result = (|| -> Result<()> {
        put(&from_path, None)?;
        let (mtime, size) = regular(&to_path, target).unwrap_or_default();
        hub.store.memory_write(|c, now, rev| {
            for (name, content, cause, mtime, size) in
                [(target, Some(merged.as_str()), Cause::Edit, mtime, size), (source, None, Cause::Delete, 0, 0)]
            {
                mf::record(
                    c,
                    &Change {
                        bot: layer,
                        name,
                        content,
                        author: Author::User,
                        author_bot: None,
                        cause,
                        message: None,
                        mtime,
                        size,
                    },
                    now,
                    rev,
                )?;
            }
            Ok(())
        })?;
        Ok(())
    })();
    if let Err(error) = result {
        put(&from_path, Some(&from)).context("The merge failed and the source could not be restored.")?;
        put(&to_path, Some(&to)).context("The merge failed and the destination could not be restored.")?;
        return Err(error);
    }
    crate::chat::memory::changed(hub, layer);
    Ok(())
}
