//! Reads every FPO's meetings from the private data repository. Read-only: nothing here writes.
//!
//! One request lists the whole repository (paths + content ids); each meeting file is then fetched
//! once and kept in the browser's cache storage under its content id, so a refresh downloads only
//! meetings that are new or changed.
use std::collections::HashMap;

use futures::future::join_all;
use wasm_bindgen::JsCast;
use wasm_bindgen_futures::JsFuture;

use crate::gh::{Gh, GhErr, BRANCH};
use crate::model::{after_reset, new_farmers_path, roster_path, Farmer, FpoInfo, Meeting, Reset, INDEX_PATH, RESET_PATH};

/// Cache storage name. The organizer app's offline helper only ever deletes "fig-…" caches.
const CACHE: &str = "agasthya-master-data";
/// Meeting files fetched at a time.
const BATCH: usize = 8;

#[derive(Clone, Debug, PartialEq)]
pub struct FpoMeeting {
    pub fpo: String,
    pub m: Meeting,
}

pub struct Snapshot {
    pub fpos: Vec<FpoInfo>,
    /// Every meeting that is not deleted, newest first.
    pub meetings: Vec<FpoMeeting>,
    /// File path -> content id, for fetching member lists later.
    pub shas: HashMap<String, String>,
}

pub async fn load(gh: &Gh, progress: impl Fn(usize, usize)) -> Result<Snapshot, GhErr> {
    let tree = gh.tree(BRANCH, true).await?;
    let index_sha = tree.get(INDEX_PATH).ok_or(GhErr::NotFound)?.to_string();
    let fpos: Vec<FpoInfo> = parse(&blob(gh, &index_sha).await?)?;
    let reset = match tree.get(RESET_PATH) {
        Some(sha) => Some(parse::<Reset>(&blob(gh, sha).await?)?.at),
        None => None,
    };

    let mut files: Vec<(String, String)> = tree
        .entries
        .iter()
        .filter(|(p, (dir, _))| !dir && p.starts_with("fpos/") && p.contains("/meetings/") && p.ends_with(".json"))
        .map(|(p, (_, sha))| (p.clone(), sha.clone()))
        .collect();
    files.sort();
    let total = files.len();
    progress(0, total);
    let mut meetings = Vec::with_capacity(total);
    let mut done = 0;
    for chunk in files.chunks(BATCH) {
        let texts = join_all(chunk.iter().map(|(_, sha)| blob(gh, sha))).await;
        for ((path, _), text) in chunk.iter().zip(texts) {
            let fpo = path.split('/').nth(1).unwrap_or_default().to_string();
            // a file that does not parse is skipped rather than hiding every other meeting
            if let Ok(m) = serde_json::from_str::<Meeting>(&text?) {
                if !m.deleted && after_reset(reset.as_deref(), &m) {
                    meetings.push(FpoMeeting { fpo, m });
                }
            }
        }
        done += chunk.len();
        progress(done, total);
    }
    meetings.sort_by(|a, b| (&b.m.date, &b.m.created_at).cmp(&(&a.m.date, &a.m.created_at)));
    let shas = tree.entries.into_iter().filter(|(_, (dir, _))| !dir).map(|(p, (_, sha))| (p, sha)).collect();
    Ok(Snapshot { fpos, meetings, shas })
}

/// An FPO's members: the master-sheet roster plus farmers registered through the app.
pub async fn members(gh: &Gh, shas: &HashMap<String, String>, fpo: &str) -> Result<Vec<Farmer>, GhErr> {
    let mut out = vec![];
    for path in [roster_path(fpo), new_farmers_path(fpo)] {
        if let Some(sha) = shas.get(&path) {
            out.extend(parse::<Vec<Farmer>>(&blob(gh, sha).await?)?);
        }
    }
    Ok(out)
}

fn parse<T: serde::de::DeserializeOwned>(text: &str) -> Result<T, GhErr> {
    serde_json::from_str(text).map_err(|e| GhErr::Other(e.to_string()))
}

/// A file's text by content id. Content ids never change meaning, so a cached copy is never stale.
async fn blob(gh: &Gh, sha: &str) -> Result<String, GhErr> {
    let key = format!("./data/{sha}");
    if let Some(text) = cache_get(&key).await {
        return Ok(text);
    }
    let text = gh.blob(sha).await?;
    cache_put(&key, &text).await;
    Ok(text)
}

async fn open() -> Option<web_sys::Cache> {
    let caches = web_sys::window()?.caches().ok()?;
    JsFuture::from(caches.open(CACHE)).await.ok()?.dyn_into().ok()
}

async fn cache_get(key: &str) -> Option<String> {
    let cache = open().await?;
    let hit = JsFuture::from(cache.match_with_str(key)).await.ok()?;
    let resp: web_sys::Response = hit.dyn_into().ok()?;
    JsFuture::from(resp.text().ok()?).await.ok()?.as_string()
}

async fn cache_put(key: &str, text: &str) {
    if let (Some(cache), Ok(resp)) = (open().await, web_sys::Response::new_with_opt_str(Some(text))) {
        let _ = JsFuture::from(cache.put_with_str(key, &resp)).await;
    }
}

/// Remove everything this app downloaded (Settings → Forget).
pub async fn clear_cache() {
    if let Some(caches) = web_sys::window().and_then(|w| w.caches().ok()) {
        let _ = JsFuture::from(caches.delete(CACHE)).await;
    }
}
