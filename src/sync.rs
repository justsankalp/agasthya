//! Offline-first sync with the private data repository on GitHub.
//!
//! Repo layout (see the data repository's README):
//!   fpos.json                                   index of FPOs
//!   fpos/<fpo>/roster.json                      members from the master sheet
//!   fpos/<fpo>/new_farmers.json                 farmers registered through the app, with their folios
//!   fpos/<fpo>/meetings/<date>_<fig>_<id>.json  one file per meeting (attendance + minutes)
//!
//! A phone only reads its own FPO's folder. Each sync: refresh the index, pull what changed in the
//! folder (by blob sha; nothing at all if the folder is unchanged), assign folios to farmers
//! registered offline, then upload meetings changed on this phone. Every write passes the file's
//! current sha, so two phones can never silently overwrite each other: on a conflict we re-read,
//! merge and retry.
use leptos::prelude::*;
use leptos::task::spawn_local;
use std::cell::Cell;
use std::collections::HashMap;
use std::sync::Arc;
use std::time::Duration;

use crate::gh::{Gh, GhErr, BRANCH};
use crate::model::{after_reset, fpo_dir, meetings_dir, merge, new_farmers_path, next_folio, roster_path, Farmer, FpoInfo, Meeting, Reset, INDEX_PATH, RESET_PATH};
use crate::state::{key, AppState, SyncState, K_RESET};
use crate::util::{self, is_online, now_iso};

const K_INDEX_SHA: &str = "fig.fpos.sha";
const K_RESET_SHA: &str = "fig.reset.sha";
/// Stored with the file shas: the folder's own sha the last time we read it.
const DIR_KEY: &str = "@dir";
const MAX_RETRY: usize = 5;

thread_local! {
    static RUNNING: Cell<bool> = const { Cell::new(false) };
    static AGAIN: Cell<bool> = const { Cell::new(false) };
}

pub fn init(st: AppState) {
    std::mem::forget(window_event_listener(leptos::ev::online, move |_| request(st)));
    std::mem::forget(window_event_listener(leptos::ev::offline, move |_| status(st)));
    // sync as soon as the app is brought back to the front (phones pause hidden tabs for hours)
    std::mem::forget(window_event_listener(leptos::ev::visibilitychange, move |_| {
        if !document().hidden() {
            request(st);
        }
    }));
    set_interval(move || request(st), Duration::from_secs(5 * 60));
    request(st);
}

fn has_key(st: AppState) -> bool {
    st.settings.with_untracked(|s| !s.token.trim().is_empty() && !s.repo.trim().is_empty())
}

fn status(st: AppState) {
    if !has_key(st) {
        st.sync.set(SyncState::NoKey);
    } else if !is_online() {
        st.sync.set(SyncState::Offline);
    }
}

/// Start a sync now (or queue one if a sync is already running).
pub fn request(st: AppState) {
    if !has_key(st) || !is_online() {
        status(st);
        return;
    }
    if RUNNING.with(Cell::get) {
        AGAIN.with(|a| a.set(true));
        return;
    }
    RUNNING.with(|r| r.set(true));
    spawn_local(async move {
        loop {
            st.sync.set(SyncState::Syncing);
            let res = run(st).await;
            match &res {
                Ok(()) => {
                    st.last_sync.set(Some(now_iso()));
                    st.sync.set(SyncState::Done);
                }
                Err(e) => {
                    web_sys::console::warn_1(&format!("sync failed: {e}").into());
                    st.sync.set(if is_online() { SyncState::Error(e.clone()) } else { SyncState::Offline });
                }
            }
            if !(AGAIN.with(|a| a.replace(false)) && res.is_ok()) {
                break;
            }
        }
        RUNNING.with(|r| r.set(false));
    });
}

async fn run(st: AppState) -> Result<(), String> {
    let (repo, token, who) = st.settings.with_untracked(|s| (s.repo.clone(), s.token.clone(), s.organizer.clone()));
    let fpo = st.fpo_id();
    let gh = Gh::new(&repo, &token);
    let root = gh.tree(BRANCH, false).await.map_err(|e| e.msg())?;

    // 1. the list of FPOs
    if let Some(sha) = root.get(INDEX_PATH) {
        if util::load::<String>(K_INDEX_SHA).as_deref() != Some(sha) || st.fpos.with_untracked(Vec::is_empty) {
            let txt = gh.blob(sha).await.map_err(|e| e.msg())?;
            let list: Vec<FpoInfo> = serde_json::from_str(&txt).map_err(|e| format!("{INDEX_PATH} is not valid: {e}"))?;
            st.fpos.set(list);
            util::save(K_INDEX_SHA, &sha.to_string());
        }
    }
    // 2. the coordinator cleared all meetings: drop those made before, on this phone too
    if let Some(sha) = root.get(RESET_PATH) {
        if util::load::<String>(K_RESET_SHA).as_deref() != Some(sha) {
            let txt = gh.blob(sha).await.map_err(|e| e.msg())?;
            let reset: Reset = serde_json::from_str(&txt).map_err(|e| format!("{RESET_PATH} is not valid: {e}"))?;
            util::save(K_RESET, &reset.at);
            st.meetings.update(|ms| ms.retain(|m| after_reset(Some(&reset.at), m)));
            util::save(K_RESET_SHA, &sha.to_string());
        }
    }
    if fpo.is_empty() {
        return Ok(());
    }

    // 3. this FPO's folder: skip the download entirely when nothing in it changed
    let k_shas = key(&fpo, "shas");
    let mut shas: HashMap<String, String> = util::load(&k_shas).unwrap_or_default();
    let fpos_sha = root.get("fpos").ok_or("This repository has no FPO data.")?;
    let fpos = gh.tree(fpos_sha, false).await.map_err(|e| e.msg())?;
    let dir_sha = fpos.get(&fpo).ok_or_else(|| format!("FPO “{fpo}” is not in the data repository."))?.to_string();
    let tree: HashMap<String, String> = if shas.get(DIR_KEY) == Some(&dir_sha) && st.roster.with_untracked(|r| !r.is_empty()) {
        shas.iter().filter(|(k, _)| *k != DIR_KEY).map(|(k, v)| (k.clone(), v.clone())).collect()
    } else {
        let t = gh.tree(&dir_sha, true).await.map_err(|e| e.msg())?;
        let base = fpo_dir(&fpo);
        t.entries.into_iter().filter(|(_, (is_dir, _))| !is_dir).map(|(p, (_, s))| (format!("{base}{p}"), s)).collect()
    };

    pull_roster(st, &gh, &fpo, &tree, &mut shas).await?;
    sync_farmers(st, &gh, &fpo, &tree, &mut shas, &who).await?;
    util::save(&k_shas, &shas);
    pull_meetings(st, &gh, &fpo, &tree, &mut shas).await?;
    shas.insert(DIR_KEY.into(), dir_sha);
    util::save(&k_shas, &shas);
    push_meetings(st, &gh, &fpo, &tree, &mut shas, &who).await?;
    util::save(&k_shas, &shas);
    Ok(())
}

async fn pull_roster(st: AppState, gh: &Gh, fpo: &str, tree: &HashMap<String, String>, shas: &mut HashMap<String, String>) -> Result<(), String> {
    let path = roster_path(fpo);
    let sha = tree.get(&path).ok_or("This FPO has no member list yet.")?;
    if shas.get(&path) == Some(sha) && st.roster.with_untracked(|r| !r.is_empty()) {
        return Ok(());
    }
    let txt = gh.blob(sha).await.map_err(|e| e.msg())?;
    let list: Vec<Farmer> = serde_json::from_str(&txt).map_err(|e| format!("{path} is not valid: {e}"))?;
    st.roster.set(Arc::new(list));
    shas.insert(path, sha.clone());
    Ok(())
}

fn parse_farmers(path: &str, txt: &str) -> Result<Vec<Farmer>, String> {
    serde_json::from_str(txt).map_err(|e| format!("{path} is not valid: {e}"))
}

async fn sync_farmers(st: AppState, gh: &Gh, fpo: &str, tree: &HashMap<String, String>, shas: &mut HashMap<String, String>, who: &str) -> Result<(), String> {
    let nf_path = new_farmers_path(fpo);
    // 1. pull the shared list if it changed
    let mut remote_sha = tree.get(&nf_path).cloned();
    let mut remote: Vec<Farmer> = st.farmers.with_untracked(|v| v.iter().filter(|f| !f.pending).cloned().collect());
    if let Some(sha) = &remote_sha {
        if shas.get(&nf_path) != Some(sha) {
            remote = parse_farmers(&nf_path, &gh.blob(sha).await.map_err(|e| e.msg())?)?;
            shas.insert(nf_path.clone(), sha.clone());
        }
    }
    st.farmers.update(|v| {
        let pending: Vec<Farmer> = v.drain(..).filter(|f| f.pending).collect();
        *v = remote.clone();
        v.extend(pending);
    });

    // 2. give farmers registered on this phone their folio numbers
    let pending: Vec<Farmer> = st.farmers.with_untracked(|v| v.iter().filter(|f| f.pending).cloned().collect());
    if pending.is_empty() {
        return Ok(());
    }
    let roster = st.roster.get_untracked();
    for _ in 0..MAX_RETRY {
        let mut list = remote.clone();
        let mut mapping: Vec<(String, String)> = vec![];
        for p in &pending {
            let id = next_folio(p.folio_letter(), roster.iter().map(|f| f.id.as_str()).chain(list.iter().map(|f| f.id.as_str())));
            let mut f = p.clone();
            f.tmp_id = Some(p.id.clone());
            f.id = id.clone();
            f.pending = false;
            list.push(f);
            mapping.push((p.id.clone(), id));
        }
        let ids: Vec<&str> = mapping.iter().map(|(_, id)| id.as_str()).collect();
        let msg = format!("New farmers {} in {fpo} (by {who})", ids.join(", "));
        let body = format!("[\n{}\n]\n", list.iter().map(|f| serde_json::to_string(f).unwrap_or_default()).collect::<Vec<_>>().join(",\n"));
        match gh.put_file(&nf_path, &body, remote_sha.as_deref(), &msg).await {
            Ok(sha) => {
                shas.insert(nf_path.clone(), sha);
                let is_mapped = |id: &str| mapping.iter().any(|(t, _)| t == id);
                st.farmers.update(|v| {
                    let still: Vec<Farmer> = v.iter().filter(|f| f.pending && !is_mapped(&f.id)).cloned().collect();
                    *v = list.clone();
                    v.extend(still);
                });
                st.meetings.update(|ms| {
                    for m in ms.iter_mut() {
                        for (tmp, id) in &mapping {
                            if let Some(a) = m.attendees.remove(tmp) {
                                m.attendees.insert(id.clone(), a);
                                m.dirty = true;
                                m.rev += 1;
                            }
                        }
                    }
                });
                return Ok(());
            }
            Err(GhErr::Conflict) => {
                // someone else added farmers meanwhile: re-read and renumber
                match gh.get_file(&nf_path).await.map_err(|e| e.msg())? {
                    Some((sha, txt)) => {
                        remote = parse_farmers(&nf_path, &txt)?;
                        remote_sha = Some(sha);
                    }
                    None => {
                        remote = vec![];
                        remote_sha = None;
                    }
                }
            }
            Err(e) => return Err(e.msg()),
        }
    }
    Err("Could not save new farmers (too many simultaneous changes). Will retry.".into())
}

async fn pull_meetings(st: AppState, gh: &Gh, fpo: &str, tree: &HashMap<String, String>, shas: &mut HashMap<String, String>) -> Result<(), String> {
    let dir = meetings_dir(fpo);
    // a meeting file this phone had downloaded is gone from GitHub (cleared by the coordinator):
    // remove the copy here too, unless this phone has changes to it that were never uploaded
    let gone: Vec<String> = shas.keys().filter(|p| p.starts_with(&dir) && !tree.contains_key(*p)).cloned().collect();
    for path in gone {
        shas.remove(&path);
        st.meetings.update(|ms| ms.retain(|m| m.dirty || m.path(fpo) != path));
    }
    let reset = util::load::<String>(K_RESET);
    for (path, sha) in tree.iter().filter(|(p, _)| p.starts_with(&dir) && p.ends_with(".json")) {
        if shas.get(path) == Some(sha) {
            continue;
        }
        let txt = gh.blob(sha).await.map_err(|e| e.msg())?;
        if let Ok(remote) = serde_json::from_str::<Meeting>(&txt) {
            if after_reset(reset.as_deref(), &remote) {
                absorb(st, remote);
            }
        }
        shas.insert(path.clone(), sha.clone());
    }
    Ok(())
}

/// Bring a meeting read from GitHub into local state.
fn absorb(st: AppState, remote: Meeting) {
    st.meetings.update(|ms| match ms.iter_mut().find(|m| m.id == remote.id) {
        Some(local) => {
            let merged = merge(local, &remote);
            let differs = merged.clean() != remote.clean();
            *local = Meeting { dirty: local.dirty && differs, ..merged };
        }
        None => ms.push(remote),
    });
}

async fn push_meetings(st: AppState, gh: &Gh, fpo: &str, tree: &HashMap<String, String>, shas: &mut HashMap<String, String>, who: &str) -> Result<(), String> {
    let reset = util::load::<String>(K_RESET);
    let dirty: Vec<Meeting> =
        st.meetings.with_untracked(|ms| ms.iter().filter(|m| m.dirty && !m.has_pending_farmers() && after_reset(reset.as_deref(), m)).cloned().collect());
    for m in dirty {
        let path = m.path(fpo);
        let mut sha = shas.get(&path).or_else(|| tree.get(&path)).cloned();
        let mut send = m.clean();
        let what = if send.deleted {
            "Delete meeting".to_string()
        } else if send.minutes.has_content() {
            format!("Attendance + minutes: {} present", send.count())
        } else {
            format!("Attendance: {} present", send.count())
        };
        let msg = format!("{fpo} · {} {}: {what} (by {who})", send.fig, send.date);
        let mut done = false;
        for _ in 0..MAX_RETRY {
            let body = serde_json::to_string_pretty(&send).map_err(|e| e.to_string())? + "\n";
            match gh.put_file(&path, &body, sha.as_deref(), &msg).await {
                Ok(new_sha) => {
                    shas.insert(path.clone(), new_sha);
                    st.meetings.update(|ms| {
                        if let Some(local) = ms.iter_mut().find(|x| x.id == m.id) {
                            let changed_meanwhile = local.rev != m.rev;
                            *local = merge(local, &send);
                            local.dirty = changed_meanwhile;
                        }
                    });
                    done = true;
                    break;
                }
                Err(GhErr::Conflict) => match gh.get_file(&path).await.map_err(|e| e.msg())? {
                    Some((s, txt)) => {
                        if let Ok(remote) = serde_json::from_str::<Meeting>(&txt) {
                            send = merge(&send, &remote).clean();
                        }
                        sha = Some(s);
                    }
                    None => sha = None,
                },
                Err(e) => return Err(e.msg()),
            }
        }
        if !done {
            return Err(format!("Could not upload {} (too many simultaneous changes). Will retry.", m.fig));
        }
    }
    Ok(())
}
