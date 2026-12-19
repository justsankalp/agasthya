//! Global app state (all reactive signals) and the actions that change it.
use leptos::prelude::*;
use std::sync::Arc;
use std::time::Duration;

use crate::i18n::Lang;
use crate::model::{ActionItem, Att, Farmer, FpoInfo, Meeting, Minutes, Settings};
use crate::search::{self, Directory, Idx};
use crate::util::{self, now_iso};

/// When the coordinator last cleared all meetings (see model::RESET_PATH).
pub const K_RESET: &str = "fig.reset";
const K_SETTINGS: &str = "fig.settings";
const K_INDEX: &str = "fig.fpos";

/// Per-FPO keys on this phone: each FPO's roster, meetings and farmers are kept apart.
pub fn key(fpo: &str, what: &str) -> String {
    format!("fig.{fpo}.{what}")
}

/// The first version only knew Sulur and stored everything under "sulur.*". Carry it over once.
fn migrate_v1() {
    let Some(old) = util::load::<serde_json::Value>("sulur.settings") else { return };
    if util::load::<serde_json::Value>(K_SETTINGS).is_none() {
        let s = Settings {
            organizer: old["organizer"].as_str().unwrap_or_default().to_string(),
            lang: serde_json::from_value(old["lang"].clone()).unwrap_or_default(),
            fpo: "sfac-2-sulur".into(),
            ..Default::default()
        };
        util::save(K_SETTINGS, &s);
        for what in ["meetings", "farmers"] {
            if let Some(v) = util::load::<serde_json::Value>(&format!("sulur.{what}")) {
                util::save(&key("sfac-2-sulur", what), &v);
            }
        }
    }
    for k in ["sulur.settings", "sulur.meetings", "sulur.farmers", "sulur.lastsync", "sulur.shas"] {
        util::remove(k);
    }
}

/// A setup link fills in the access key and locks the phone to its FPO, then is wiped from the
/// address bar. Current links are `#join=<scrambled key + FPO>`; links sent before that were
/// `#key=<token>&fpo=<id>` and still work.
fn take_setup_link(settings: &mut Settings) -> bool {
    let Some(w) = web_sys::window() else { return false };
    let hash = w.location().hash().unwrap_or_default();
    let (token, fpo) = if let Some(blob) = hash.strip_prefix("#join=") {
        match crate::model::decode_invite(blob) {
            Some(v) => v,
            None => return false,
        }
    } else if let Some(rest) = hash.strip_prefix("#key=") {
        let mut parts = rest.split('&');
        let token = js_sys::decode_uri_component(parts.next().unwrap_or("")).map(String::from).unwrap_or_default();
        let fpo = parts.find_map(|p| p.strip_prefix("fpo=")).unwrap_or_default().to_string();
        (token.trim().to_string(), fpo)
    } else {
        return false;
    };
    if token.is_empty() {
        return false;
    }
    settings.token = token;
    if fpo == crate::model::ALL_FPOS {
        // a master organizer's link: all FPOs; also unlocks a phone locked by an organizer's link
        settings.fpo_locked = false;
    } else if !fpo.is_empty() {
        // an organizer's link: this phone works with that FPO only
        settings.fpo = fpo;
        settings.fpo_chosen = true;
        settings.fpo_locked = true;
    }
    if let Ok(h) = w.history() {
        let path = w.location().pathname().unwrap_or_default();
        let _ = h.replace_state_with_url(&wasm_bindgen::JsValue::NULL, "", Some(&format!("{path}#/")));
    }
    true
}

#[derive(Clone, Debug, PartialEq)]
pub enum Route {
    Home,
    Meeting(String),
    Minutes(String),
    Farmers,
    Settings,
}

impl Route {
    pub fn from_hash() -> Route {
        let h = web_sys::window().and_then(|w| w.location().hash().ok()).unwrap_or_default();
        let h = h.trim_start_matches('#').trim_start_matches('/');
        let mut parts = h.splitn(2, '/');
        match (parts.next().unwrap_or(""), parts.next()) {
            ("meeting", Some(rest)) if !rest.is_empty() => match rest.split_once('/') {
                Some((id, "minutes")) => Route::Minutes(id.to_string()),
                _ => Route::Meeting(rest.trim_end_matches('/').to_string()),
            },
            ("farmers", _) => Route::Farmers,
            ("settings", _) => Route::Settings,
            _ => Route::Home,
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum Dialog {
    NewMeeting(Option<String>),
    NewFarmer { meeting: String, prefill: String },
    Profile(String),
}

#[derive(Clone, Debug, PartialEq)]
pub struct Undo {
    pub meeting: String,
    pub farmer: String,
    pub present: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Toast {
    pub id: u64,
    pub msg: String,
    pub undo: Option<Undo>,
}

#[derive(Clone, Debug, PartialEq)]
pub enum SyncState {
    NoKey,
    Offline,
    Syncing,
    Done,
    Error(String),
}

#[derive(Clone, Copy)]
pub struct AppState {
    pub settings: RwSignal<Settings>,
    /// The FPO this page works with. Fixed for the life of the page: switching reloads.
    pub fpo: StoredValue<String>,
    /// All FPOs in the data repository.
    pub fpos: RwSignal<Vec<FpoInfo>>,
    /// Members of this FPO from the master sheet, downloaded from the private repository.
    pub roster: RwSignal<Arc<Vec<Farmer>>>,
    /// Set when the setup screen should show the "FPO" step even though one is chosen.
    pub picking_fpo: RwSignal<bool>,
    pub meetings: RwSignal<Vec<Meeting>>,
    /// Farmers added through the app: synced ones (with folio) and pending ones (tmp- ids).
    pub farmers: RwSignal<Vec<Farmer>>,
    pub dir: Memo<Arc<Directory>>,
    pub route: RwSignal<Route>,
    pub dialog: RwSignal<Option<Dialog>>,
    pub toast: RwSignal<Option<Toast>>,
    pub sync: RwSignal<SyncState>,
    pub last_sync: RwSignal<Option<String>>,
    /// Search text on the meeting screen.
    pub meeting_q: RwSignal<String>,
    tick: RwSignal<u64>,
}

pub fn use_st() -> AppState {
    expect_context::<AppState>()
}

impl Default for AppState {
    fn default() -> Self {
        Self::new()
    }
}

impl AppState {
    pub fn new() -> Self {
        migrate_v1();
        let mut s0 = util::load::<Settings>(K_SETTINGS).unwrap_or_default();
        if take_setup_link(&mut s0) {
            util::save(K_SETTINGS, &s0);
        }
        let fpo = s0.fpo.clone();
        let settings = RwSignal::new(s0);
        let fpos = RwSignal::new(util::load::<Vec<FpoInfo>>(K_INDEX).unwrap_or_default());
        let roster = RwSignal::new(Arc::new(if fpo.is_empty() { vec![] } else { util::load::<Vec<Farmer>>(&key(&fpo, "roster")).unwrap_or_default() }));
        let has = !fpo.is_empty();
        let reset = util::load::<String>(K_RESET);
        let mut ms0 = has.then(|| util::load::<Vec<Meeting>>(&key(&fpo, "meetings"))).flatten().unwrap_or_default();
        ms0.retain(|m| crate::model::after_reset(reset.as_deref(), m));
        let meetings = RwSignal::new(ms0);
        let farmers = RwSignal::new(has.then(|| util::load::<Vec<Farmer>>(&key(&fpo, "farmers"))).flatten().unwrap_or_default());
        let last_sync = RwSignal::new(has.then(|| util::load::<String>(&key(&fpo, "lastsync"))).flatten());
        let base: Memo<Arc<Vec<Arc<Idx>>>> = Memo::new(move |_| roster.with(|r| Arc::new(search::index(r))));
        let dir = Memo::new(move |_| {
            let b = base.get();
            farmers.with(|v| Arc::new(Directory::build(&b, v)))
        });

        Effect::new(move |_| settings.with(|s| util::save(K_SETTINGS, s)));
        Effect::new(move |_| fpos.with(|f| util::save(K_INDEX, f)));
        if !fpo.is_empty() {
            let (k_r, k_m, k_f, k_l) = (key(&fpo, "roster"), key(&fpo, "meetings"), key(&fpo, "farmers"), key(&fpo, "lastsync"));
            Effect::new(move |prev: Option<()>| {
                // the roster is saved only when a new copy is downloaded, not at start-up
                roster.track();
                if prev.is_some() {
                    roster.with_untracked(|r| util::save(&k_r, &**r));
                }
            });
            Effect::new(move |_| meetings.with(|m| util::save(&k_m, m)));
            Effect::new(move |_| farmers.with(|f| util::save(&k_f, f)));
            Effect::new(move |_| last_sync.with(|l| if let Some(l) = l { util::save(&k_l, l) }));
        }

        AppState {
            settings,
            fpo: StoredValue::new(fpo),
            fpos,
            roster,
            picking_fpo: RwSignal::new(false),
            meetings,
            farmers,
            dir,
            route: RwSignal::new(Route::from_hash()),
            dialog: RwSignal::new(None),
            toast: RwSignal::new(None),
            sync: RwSignal::new(SyncState::NoKey),
            last_sync,
            meeting_q: RwSignal::new(String::new()),
            tick: RwSignal::new(0),
        }
    }

    pub fn fpo_id(&self) -> String {
        self.fpo.get_value()
    }

    pub fn fpo_info(&self) -> Option<FpoInfo> {
        let id = self.fpo.get_value();
        self.fpos.with(|v| v.iter().find(|f| f.id == id).cloned())
    }

    /// "Sulur" (falls back to the id until the index has been downloaded).
    pub fn fpo_name(&self) -> String {
        self.fpo_info().map(|f| f.name).unwrap_or_else(|| self.fpo.get_value())
    }

    /// Work with another FPO. Its data is kept apart, so the page simply reloads.
    pub fn switch_fpo(&self, id: &str) {
        if self.locked() {
            return;
        }
        let old = self.fpo.get_value();
        // the old roster can always be downloaded again; drop it to save space if nothing is waiting to upload
        if !old.is_empty() && old != id && self.pending_count_untracked() == 0 {
            util::remove(&key(&old, "roster"));
            util::remove(&key(&old, "shas"));
        }
        let mut s = self.settings.get_untracked();
        s.fpo = id.to_string();
        s.fpo_chosen = true;
        if s.lang != Lang::En {
            if let Some(f) = self.fpos.with_untracked(|v| v.iter().find(|f| f.id == id).cloned()) {
                s.lang = Lang::local_for(&f.cluster);
            }
        }
        util::save(K_SETTINGS, &s);
        if let Some(w) = web_sys::window() {
            let path = w.location().pathname().unwrap_or_default();
            let _ = w.location().replace(&format!("{path}#/"));
            let _ = w.location().reload();
        }
    }

    /// Set up from an organizer's setup link: this phone stays with its one FPO.
    pub fn locked(&self) -> bool {
        self.settings.with(|s| s.fpo_locked)
    }

    /// The coordinator unlocks a phone (e.g. after opening an organizer's link on their own phone)
    /// by typing the access key. Returns false if the key does not match.
    pub fn unlock_fpos(&self, typed_key: &str) -> bool {
        let ok = self.settings.with_untracked(|s| !s.token.is_empty() && s.token == typed_key.trim());
        if ok {
            self.settings.update(|s| s.fpo_locked = false);
        }
        ok
    }

    /// Keep the current FPO (the organizer confirmed the suggested one).
    pub fn confirm_fpo(&self) {
        self.settings.update(|s| s.fpo_chosen = true);
        util::save(K_SETTINGS, &self.settings.get_untracked());
        self.picking_fpo.set(false);
    }

    pub fn lang(&self) -> Lang {
        self.settings.with(|s| s.lang)
    }

    /// Pick the string for the current language (reactive).
    pub fn tx(&self, en: &'static str, ta: &'static str) -> &'static str {
        crate::i18n::tr(self.lang(), en, ta)
    }

    /// Choose between three already-built texts (for text with numbers or names in it).
    pub fn pick<T>(&self, en: T, ta: T, kn: T) -> T {
        crate::i18n::pick(self.lang(), en, ta, kn)
    }

    /// The local language offered next to English: Kannada for NABARD-2 FPOs, Tamil for the rest.
    /// None before an FPO is chosen (then all three are offered).
    pub fn local_lang(&self) -> Option<Lang> {
        self.fpo_info().map(|f| Lang::local_for(&f.cluster))
    }

    pub fn organizer(&self) -> String {
        self.settings.with_untracked(|s| s.organizer.clone())
    }

    pub fn pending_count(&self) -> usize {
        self.meetings.with(|ms| ms.iter().filter(|m| m.dirty).count()) + self.farmers.with(|v| v.iter().filter(|f| f.pending).count())
    }

    pub fn pending_count_untracked(&self) -> usize {
        self.meetings.with_untracked(|ms| ms.iter().filter(|m| m.dirty).count()) + self.farmers.with_untracked(|v| v.iter().filter(|f| f.pending).count())
    }

    pub fn is_present_untracked(&self, mid: &str, fid: &str) -> bool {
        self.meetings.with_untracked(|ms| ms.iter().find(|m| m.id == mid).is_some_and(|m| m.is_present(fid)))
    }

    pub fn set_present(&self, mid: &str, fid: &str, present: bool) {
        let by = self.organizer();
        self.meetings.update(|ms| {
            if let Some(m) = ms.iter_mut().find(|m| m.id == mid) {
                m.attendees.insert(fid.to_string(), Att { present, at: now_iso(), by });
                m.dirty = true;
                m.rev += 1;
            }
        });
        self.touch();
    }

    pub fn create_meeting(&self, fig: String, date: String, topic: String) -> String {
        let now = now_iso();
        let m = Meeting {
            id: util::uid(),
            fig,
            date,
            topic,
            created_at: now.clone(),
            created_by: self.organizer(),
            updated_at: now,
            dirty: true,
            rev: 1,
            ..Default::default()
        };
        let id = m.id.clone();
        self.meetings.update(|ms| ms.push(m));
        self.touch();
        id
    }

    /// Change one meeting and queue it for upload.
    pub fn edit_meeting(&self, mid: &str, f: impl FnOnce(&mut Meeting)) {
        self.meetings.update(|ms| {
            if let Some(m) = ms.iter_mut().find(|m| m.id == mid) {
                f(m);
                m.dirty = true;
                m.rev += 1;
            }
        });
        self.touch();
    }

    pub fn set_topic(&self, mid: &str, topic: String) {
        let now = now_iso();
        self.edit_meeting(mid, |m| {
            m.topic = topic;
            m.updated_at = now;
        });
    }

    /// Save the text parts of the minutes (discussion, decisions, next meeting).
    pub fn set_minutes_text(&self, mid: &str, f: impl FnOnce(&mut Minutes)) {
        let (now, by) = (now_iso(), self.organizer());
        self.edit_meeting(mid, |m| {
            f(&mut m.minutes);
            m.minutes.at = now;
            m.minutes.by = by;
        });
    }

    /// Add or change one action item.
    pub fn put_action(&self, mid: &str, mut a: ActionItem) {
        a.at = now_iso();
        a.by = self.organizer();
        self.edit_meeting(mid, |m| match m.minutes.actions.iter_mut().find(|x| x.id == a.id) {
            Some(x) => *x = a,
            None => m.minutes.actions.push(a),
        });
    }

    pub fn delete_meeting(&self, mid: &str) {
        self.meetings.update(|ms| {
            if let Some(m) = ms.iter_mut().find(|m| m.id == mid) {
                m.deleted = true;
                m.updated_at = now_iso();
                m.dirty = true;
                m.rev += 1;
            }
        });
        self.touch();
    }

    pub fn add_farmer(&self, f: Farmer) {
        self.farmers.update(|v| v.push(f));
        self.touch();
    }

    pub fn notify(&self, msg: String, undo: Option<Undo>) {
        let id = (js_sys::Math::random() * 1e12) as u64;
        let ms = if undo.is_some() { 5000 } else { 3000 };
        self.toast.set(Some(Toast { id, msg, undo }));
        let toast = self.toast;
        set_timeout(
            move || {
                if toast.with_untracked(|t| t.as_ref().map(|t| t.id)) == Some(id) {
                    toast.set(None);
                }
            },
            Duration::from_millis(ms),
        );
    }

    /// Something changed locally: sync a few seconds after the last change.
    pub fn touch(&self) {
        let st = *self;
        self.tick.update(|t| *t += 1);
        let t = self.tick.get_untracked();
        set_timeout(
            move || {
                if st.tick.get_untracked() == t {
                    crate::sync::request(st);
                }
            },
            Duration::from_secs(4),
        );
    }
}
