//! Master view: a read-only overview of every FPO's FIG meetings, for master organizers.
//!
//! Served at …/agasthya/master/ and built from the same code as the organizers' app. It reads the
//! same private data repository and never writes to it: there is no editing anywhere in this app.
//! Its settings live under "master.*" in local storage, separate from the organizer app's "fig.*".
mod data;
mod views;

use leptos::prelude::*;
use leptos::task::spawn_local;
use serde::{Deserialize, Serialize};
use std::cell::Cell;
use std::collections::HashMap;
use std::sync::Arc;

use crate::gh::Gh;
use crate::model::{decode_invite, Farmer, DEFAULT_REPO};
use crate::util;
use crate::views::icon;
pub use data::{FpoMeeting, Snapshot};

const K_SETTINGS: &str = "master.settings";
/// Refresh when brought back to the front after this long.
const STALE_MS: f64 = 2.0 * 60.0 * 1000.0;

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
struct MasterSettings {
    key: String,
    repo: String,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Status {
    Idle,
    Loading(usize, usize),
    Ready,
    Error(String),
}

#[derive(Clone, Debug, PartialEq)]
pub enum Route {
    Overview,
    Fpo(String),
    Meeting(String, String),
    Settings,
}

impl Route {
    fn parse(hash: &str) -> Route {
        let parts: Vec<&str> = hash.trim_start_matches('#').trim_start_matches('/').split('/').collect();
        match parts.as_slice() {
            ["fpo", f] => Route::Fpo(f.to_string()),
            ["fpo", f, "m", m] => Route::Meeting(f.to_string(), m.to_string()),
            ["settings"] => Route::Settings,
            _ => Route::Overview,
        }
    }
}

#[derive(Clone, Copy)]
pub struct Master {
    pub key: RwSignal<String>,
    pub repo: RwSignal<String>,
    pub data: RwSignal<Option<Arc<Snapshot>>>,
    pub status: RwSignal<Status>,
    pub route: RwSignal<Route>,
    /// Period shown, in days; 0 = all time.
    pub period: RwSignal<i64>,
    /// Cluster filter; empty = all.
    pub cluster: RwSignal<String>,
    pub members: RwSignal<HashMap<String, Arc<Vec<Farmer>>>>,
    pub loaded_at: RwSignal<Option<f64>>,
}

thread_local! {
    static RUNNING: Cell<bool> = const { Cell::new(false) };
}

pub fn use_master() -> Master {
    expect_context::<Master>()
}

impl Master {
    fn new() -> Self {
        let mut s = util::load::<MasterSettings>(K_SETTINGS).unwrap_or_default();
        if let Some(key) = take_view_link() {
            s.key = key;
            util::save(K_SETTINGS, &s);
        }
        let route = Route::parse(&window().location().hash().unwrap_or_default());
        Master {
            key: RwSignal::new(s.key),
            repo: RwSignal::new(if s.repo.trim().is_empty() { DEFAULT_REPO.to_string() } else { s.repo }),
            data: RwSignal::new(None),
            status: RwSignal::new(Status::Idle),
            route: RwSignal::new(route),
            period: RwSignal::new(30),
            cluster: RwSignal::new(String::new()),
            members: RwSignal::new(HashMap::new()),
            loaded_at: RwSignal::new(None),
        }
    }

    fn gh(&self) -> Gh {
        Gh::new(&self.repo.get_untracked(), &self.key.get_untracked())
    }

    pub fn has_key(&self) -> bool {
        self.key.with(|k| !k.trim().is_empty())
    }

    pub fn save_settings(&self) {
        let s = MasterSettings { key: self.key.get_untracked().trim().to_string(), repo: self.repo.get_untracked().trim().to_string() };
        util::save(K_SETTINGS, &s);
    }

    /// Download what changed since the last look (everything, the first time).
    pub fn refresh(&self) {
        if !self.has_key() || RUNNING.with(Cell::get) {
            return;
        }
        RUNNING.with(|r| r.set(true));
        let me = *self;
        let gh = self.gh();
        spawn_local(async move {
            me.status.set(Status::Loading(0, 0));
            let res = data::load(&gh, |done, total| me.status.set(Status::Loading(done, total))).await;
            match res {
                Ok(snap) => {
                    me.data.set(Some(Arc::new(snap)));
                    me.members.set(HashMap::new());
                    me.loaded_at.set(Some(js_sys::Date::now()));
                    me.status.set(Status::Ready);
                }
                Err(e) => {
                    let msg = if util::is_online() { e.msg() } else { "No internet connection.".to_string() };
                    me.status.set(Status::Error(msg));
                }
            }
            RUNNING.with(|r| r.set(false));
        });
    }

    /// Make sure an FPO's member list is loaded (for names and FIG sizes).
    pub fn want_members(&self, fpo: &str) {
        if self.members.with_untracked(|m| m.contains_key(fpo)) {
            return;
        }
        let Some(snap) = self.data.get_untracked() else { return };
        let (me, gh, fpo) = (*self, self.gh(), fpo.to_string());
        spawn_local(async move {
            if let Ok(v) = data::members(&gh, &snap.shas, &fpo).await {
                me.members.update(|m| {
                    m.insert(fpo, Arc::new(v));
                });
            }
        });
    }

    pub fn fpo_name(&self, id: &str) -> String {
        self.data
            .with(|d| d.as_ref().and_then(|s| s.fpos.iter().find(|f| f.id == id).map(|f| f.name.clone())))
            .unwrap_or_else(|| id.to_string())
    }

    pub fn forget(&self) {
        util::remove(K_SETTINGS);
        self.key.set(String::new());
        self.data.set(None);
        self.members.set(HashMap::new());
        self.status.set(Status::Idle);
        spawn_local(data::clear_cache());
    }
}

/// A master view link (`…/master/#view=<scrambled key>`) fills in the key, then is wiped from the
/// address bar.
fn take_view_link() -> Option<String> {
    let w = web_sys::window()?;
    let hash = w.location().hash().ok()?;
    let blob = hash.strip_prefix("#view=")?;
    let (key, _) = decode_invite(blob)?;
    if let Ok(h) = w.history() {
        let path = w.location().pathname().unwrap_or_default();
        let _ = h.replace_state_with_url(&wasm_bindgen::JsValue::NULL, "", Some(&format!("{path}#/")));
    }
    Some(key)
}

#[component]
pub fn App() -> impl IntoView {
    let me = Master::new();
    provide_context(me);
    std::mem::forget(window_event_listener(leptos::ev::hashchange, move |_| {
        me.route.set(Route::parse(&window().location().hash().unwrap_or_default()));
        window().scroll_to_with_x_and_y(0.0, 0.0);
    }));
    std::mem::forget(window_event_listener(leptos::ev::visibilitychange, move |_| {
        let stale = me.loaded_at.get_untracked().is_none_or(|t| js_sys::Date::now() - t > STALE_MS);
        if !document().hidden() && stale {
            me.refresh();
        }
    }));
    me.refresh();

    view! {
        {move || {
            if !me.has_key() {
                return view! { <Welcome /> }.into_any();
            }
            match me.route.get() {
                Route::Settings => view! { <SettingsView /> }.into_any(),
                route => {
                    view! {
                        <Topbar active="overview" />
                        <main class="wrap">
                            <LoadState />
                            {move || {
                                me.data
                                    .get()
                                    .map(|_| match route.clone() {
                                        Route::Fpo(f) => view! { <views::FpoView fpo=f /> }.into_any(),
                                        Route::Meeting(f, m) => view! { <views::MeetingView fpo=f id=m /> }.into_any(),
                                        _ => view! { <views::Overview /> }.into_any(),
                                    })
                            }}
                        </main>
                    }
                        .into_any()
                }
            }
        }}
    }
}

#[component]
fn Topbar(active: &'static str) -> impl IntoView {
    let me = use_master();
    let updated = move || {
        me.loaded_at.get().map(|t| {
            let d = js_sys::Date::new(&wasm_bindgen::JsValue::from_f64(t));
            format!("Updated {:02}:{:02}", d.get_hours(), d.get_minutes())
        })
    };
    view! {
        <header class="topbar">
            <div class="wrap topbar-in">
                <a class="brand" href="#/">
                    <span class="logo">{icon("leaf")}</span>
                    <span class="brand-t">
                        <b>"All FPOs"</b>
                        <small>"Master view · FIG meetings"</small>
                    </span>
                </a>
                <div class="top-r">
                    <span class="pill ro" title="This view cannot change any data">
                        {icon("lock")}
                        "Read only"
                    </span>
                    <button
                        type="button"
                        class="sync ok"
                        on:click=move |_| me.refresh()
                        title="Check for new meetings"
                        disabled=move || matches!(me.status.get(), Status::Loading(..))
                    >
                        {icon("sync")}
                        <span>{move || if matches!(me.status.get(), Status::Loading(..)) { "Updating…".to_string() } else { updated().unwrap_or_else(|| "Refresh".into()) }}</span>
                    </button>
                </div>
            </div>
            <nav class="wrap tabs" aria-label="Main">
                <a href="#/" class:on=move || active == "overview">"Overview"</a>
                <a href="#/settings" class:on=move || active == "settings">"Settings"</a>
            </nav>
        </header>
    }
}

/// Progress while downloading, or what went wrong.
#[component]
fn LoadState() -> impl IntoView {
    let me = use_master();
    move || match me.status.get() {
        Status::Loading(done, total) if me.data.with(Option::is_none) => {
            let what = if total == 0 { "Reading the data repository…".to_string() } else { format!("Downloading meetings… {done} of {total}") };
            Some(view! { <div class="loading"><span class="spinner"></span><span>{what}</span></div> }.into_any())
        }
        Status::Error(e) => Some(
            view! {
                <div class="card stack errcard">
                    <b>"Could not load the meetings"</b>
                    <span>{e}</span>
                    <div class="btnrow">
                        <button type="button" class="btn" on:click=move |_| me.refresh()>"Try again"</button>
                        <a class="btn ghost" href="#/settings">"Settings"</a>
                    </div>
                </div>
            }
                .into_any(),
        ),
        _ => None,
    }
}

#[component]
fn Welcome() -> impl IntoView {
    let me = use_master();
    let key = RwSignal::new(String::new());
    let submit = move |ev: leptos::ev::SubmitEvent| {
        ev.prevent_default();
        let k = key.get_untracked().trim().to_string();
        if !k.is_empty() {
            me.key.set(k);
            me.save_settings();
            me.refresh();
        }
    };
    view! {
        <main class="wrap narrow welcome">
            <div class="welcome-top">
                <span class="logo big">{icon("leaf")}</span>
            </div>
            <h1>"Master view"</h1>
            <p class="lede">
                "A read-only overview of every FPO's FIG meetings: attendance, minutes and action items. Nothing can be changed from here."
            </p>
            <form class="card stack" on:submit=submit>
                <label class="fld">
                    <span>"Access key"</span>
                    <input class="inp" type="password" autocomplete="off" spellcheck="false" prop:value=move || key.get() on:input=move |ev| key.set(event_target_value(&ev)) />
                    <span class="hint">"Or open the master view link your coordinator sent."</span>
                </label>
                <div class="row-end">
                    <button type="submit" class="btn primary">"Open"</button>
                </div>
            </form>
        </main>
    }
}

#[component]
fn SettingsView() -> impl IntoView {
    let me = use_master();
    let key = RwSignal::new(me.key.get_untracked());
    let repo = RwSignal::new(me.repo.get_untracked());
    let saved = RwSignal::new(false);
    let save = move |ev: leptos::ev::SubmitEvent| {
        ev.prevent_default();
        me.key.set(key.get_untracked().trim().to_string());
        let r = repo.get_untracked().trim().to_string();
        me.repo.set(if r.is_empty() { DEFAULT_REPO.to_string() } else { r });
        me.save_settings();
        saved.set(true);
        me.refresh();
    };
    let forget = move |_| {
        if util::confirm("Remove the access key and the downloaded meetings from this device?") {
            me.forget();
            util::set_hash("#/");
        }
    };
    view! {
        <Topbar active="settings" />
        <main class="wrap narrow">
            <section class="hero compact">
                <h1>"Settings"</h1>
            </section>
            <form class="card stack" on:submit=save>
                <h2>"Access"</h2>
                <label class="fld">
                    <span>"Access key"</span>
                    <input class="inp" type="password" autocomplete="off" spellcheck="false" prop:value=move || key.get() on:input=move |ev| key.set(event_target_value(&ev)) />
                    <span class="hint">
                        "This view only reads data. For extra safety the coordinator can give it a key with Contents: read-only permission."
                    </span>
                </label>
                <details class="adv">
                    <summary>"Advanced"</summary>
                    <label class="fld">
                        <span>"Data repository"</span>
                        <input class="inp" autocomplete="off" spellcheck="false" prop:value=move || repo.get() on:input=move |ev| repo.set(event_target_value(&ev)) />
                    </label>
                </details>
                <div class="row-end">
                    <Show when=move || saved.get()>
                        <span class="okline">"Saved"</span>
                    </Show>
                    <button type="submit" class="btn primary">"Save"</button>
                </div>
            </form>
            <section class="card stack">
                <h2>"This device"</h2>
                <p class="muted">"Meetings are kept on this device so the view opens quickly. Remove them when you hand the device to someone else."</p>
                <div class="btnrow">
                    <button type="button" class="btn" on:click=forget>
                        {icon("trash")}
                        "Forget key and data"
                    </button>
                </div>
            </section>
            <p class="muted version">"App version " {crate::views::APP_VERSION}</p>
        </main>
    }
}
