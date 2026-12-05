use leptos::prelude::*;

use super::{icon, LangToggle, Topbar};
use crate::i18n::{fmt_date, pick};
use crate::model::DEFAULT_REPO;
use crate::state::{use_st, SyncState};
use crate::util::{self, download, today};

/// Set by the deploy workflow (short commit id); "dev" for local builds.
const APP_VERSION: &str = match option_env!("APP_VERSION") {
    Some(v) => v,
    None => "dev",
};

#[component]
pub fn SettingsView() -> impl IntoView {
    let st = use_st();
    let (name0, key0, repo0) = st.settings.with_untracked(|s| (s.organizer.clone(), s.token.clone(), s.repo.clone()));
    let name = RwSignal::new(name0);
    let key = RwSignal::new(key0);
    let repo = RwSignal::new(repo0);
    let show_key = RwSignal::new(false);

    let save_name = move |ev: leptos::ev::SubmitEvent| {
        ev.prevent_default();
        let n = name.get_untracked().trim().to_string();
        if !n.is_empty() {
            st.settings.update(|s| s.organizer = n);
            st.notify(st.tx("Saved", "சேமிக்கப்பட்டது").to_string(), None);
        }
    };
    let save_sync = move |ev: leptos::ev::SubmitEvent| {
        ev.prevent_default();
        let r = repo.get_untracked().trim().to_string();
        st.settings.update(|s| {
            s.token = key.get_untracked().trim().to_string();
            s.repo = if r.is_empty() { DEFAULT_REPO.into() } else { r };
        });
        st.notify(st.tx("Saved", "சேமிக்கப்பட்டது").to_string(), None);
        crate::sync::request(st);
    };
    let export_all = move |_| {
        let csv = st.meetings.with_untracked(|ms| super::meeting::attendance_csv(ms, st));
        download(&format!("{}-attendance-{}.csv", st.fpo_id(), today()), &csv, "text/csv;charset=utf-8");
    };
    let export_minutes = move |_| {
        let csv = st.meetings.with_untracked(|ms| super::minutes::minutes_csv(ms, st));
        download(&format!("{}-minutes-{}.csv", st.fpo_id(), today()), &csv, "text/csv;charset=utf-8");
    };
    let setup_link = move || {
        let w = window();
        let (origin, path) = (w.location().origin().unwrap_or_default(), w.location().pathname().unwrap_or_default());
        let token = st.settings.with_untracked(|s| s.token.clone());
        format!("{origin}{path}#key={}&fpo={}", String::from(js_sys::encode_uri_component(&token)), st.fpo_id())
    };
    let share_link = move |_| {
        let (fpo, link) = (st.fpo_name(), setup_link());
        let msg = st.pick(
            format!("FIG meetings app – {fpo} FPO.\nOpen this link and enter your name (please don't forward it):\n{link}"),
            format!("FIG கூட்டங்கள் செயலி – {fpo} FPO.\nஇந்த இணைப்பைத் திறந்து உங்கள் பெயரை உள்ளிடவும் (வேறு யாருடனும் பகிர வேண்டாம்):\n{link}"),
            format!("FIG ಸಭೆಗಳ ಆ್ಯಪ್ – {fpo} FPO.\nಈ ಲಿಂಕ್ ತೆರೆದು ನಿಮ್ಮ ಹೆಸರನ್ನು ನಮೂದಿಸಿ (ಬೇರೆಯವರಿಗೆ ಕಳುಹಿಸಬೇಡಿ):\n{link}"),
        );
        util::share_text("FIG meetings", &msg);
    };
    let copy_link = move |_| {
        let ok = util::copy_text(&setup_link());
        st.notify(if ok { st.tx("Link copied", "இணைப்பு நகலெடுக்கப்பட்டது") } else { st.tx("Could not copy", "நகலெடுக்க முடியவில்லை") }.to_string(), None);
    };

    let status = move || {
        let lang = st.lang();
        let pend = st.pending_count();
        let last = st.last_sync.get().map(|t| {
            let d = fmt_date(lang, &t[..10.min(t.len())]);
            pick(lang, format!("Last synced {d}"), format!("கடைசி ஒத்திசைவு: {d}"), format!("ಕೊನೆಯ ಸಿಂಕ್: {d}"))
        });
        let state_line = match st.sync.get() {
            SyncState::NoKey => st.tx("Sync is off. Add the access key below.", "ஒத்திசைவு இல்லை. கீழே சாவியைச் சேர்க்கவும்.").to_string(),
            SyncState::Offline => st.tx("No internet. Changes are saved on this phone.", "இணையம் இல்லை. மாற்றங்கள் இந்த கைபேசியில் சேமிக்கப்பட்டுள்ளன.").to_string(),
            SyncState::Syncing => st.tx("Syncing…", "ஒத்திசைக்கிறது…").to_string(),
            SyncState::Error(e) => format!("{} {e}", st.tx("Sync failed:", "ஒத்திசைவு தோல்வி:")),
            SyncState::Done => st.tx("Connected to the private data repository.", "தனிப்பட்ட தரவுக் களஞ்சியத்துடன் இணைக்கப்பட்டுள்ளது.").to_string(),
        };
        let pend_line = match pend {
            0 => st.tx("Everything is synced.", "அனைத்தும் ஒத்திசைந்தன.").to_string(),
            n => pick(
                lang,
                format!("{n} changes waiting to sync."),
                format!("{n} மாற்றங்கள் ஒத்திசைக்கக் காத்திருக்கின்றன."),
                format!("{n} ಬದಲಾವಣೆಗಳು ಸಿಂಕ್‌ಗಾಗಿ ಕಾಯುತ್ತಿವೆ."),
            ),
        };
        view! {
            <ul class="status">
                <li>{state_line}</li>
                <li>{pend_line}</li>
                {last.map(|l| view! { <li class="muted">{l}</li> })}
            </ul>
        }
    };

    view! {
        <Topbar active="settings" />
        <main class="wrap narrow">
            <section class="hero compact">
                <h1>{move || st.tx("Settings", "அமைப்புகள்")}</h1>
            </section>

            <form class="card stack" on:submit=save_name>
                <h2>{move || st.tx("Organizer", "ஒருங்கிணைப்பாளர்")}</h2>
                <label class="fld">
                    <span>{move || st.tx("Your name", "உங்கள் பெயர்")}</span>
                    <input class="inp" autocapitalize="words" prop:value=move || name.get() on:input=move |ev| name.set(event_target_value(&ev)) />
                </label>
                <div class="row-end">
                    <button type="submit" class="btn">{move || st.tx("Save", "சேமி")}</button>
                </div>
            </form>

            <section class="card stack">
                <h2>{move || st.tx("Language", "மொழி")}</h2>
                <LangToggle />
            </section>

            <section class="card stack">
                <div class="card-h">
                    <div>
                        <h2>"FPO"</h2>
                        <p class="muted">
                            {move || {
                                let i = st.fpo_info().unwrap_or_default();
                                let (f, c, n) = (st.fpo_name(), i.cluster, st.dir.with(|d| d.all.len()));
                                st.pick(format!("{f} · {c} · {n} farmers"), format!("{f} · {c} · {n} விவசாயிகள்"), format!("{f} · {c} · {n} ರೈತರು"))
                            }}
                        </p>
                    </div>
                    <button type="button" class="btn sm" on:click=move |_| st.picking_fpo.set(true)>
                        {move || st.tx("Change FPO", "FPO-வை மாற்று")}
                    </button>
                </div>
            </section>

            <form class="card stack" on:submit=save_sync>
                <div class="card-h">
                    <h2>{move || st.tx("Sync", "ஒத்திசைவு")}</h2>
                    <button type="button" class="btn sm" on:click=move |_| crate::sync::request(st)>
                        {icon("sync")}
                        {move || st.tx("Sync now", "இப்போது ஒத்திசை")}
                    </button>
                </div>
                {status}
                <label class="fld">
                    <span>{move || st.tx("Access key", "அணுகல் சாவி")}</span>
                    <div class="inp-row">
                        <input
                            class="inp"
                            type=move || if show_key.get() { "text" } else { "password" }
                            autocomplete="off"
                            spellcheck="false"
                            prop:value=move || key.get()
                            on:input=move |ev| key.set(event_target_value(&ev))
                        />
                        <button type="button" class="btn" on:click=move |_| show_key.update(|v| *v = !*v)>
                            {move || if show_key.get() { st.tx("Hide", "மறை") } else { st.tx("Show", "காட்டு") }}
                        </button>
                    </div>
                    <span class="hint">
                        {move || st.tx(
                            "A GitHub fine-grained token with Contents: read & write on the private data repository only. If a phone is lost, revoke the token on GitHub and share a new one.",
                            "தனிப்பட்ட தரவுக் களஞ்சியத்தில் மட்டும் Contents: read & write அனுமதி கொண்ட GitHub token. கைபேசி தொலைந்தால் GitHub-இல் token-ஐ ரத்து செய்து புதியதைப் பகிரவும்.",
                        )}
                    </span>
                </label>
                <details class="adv">
                    <summary>{move || st.tx("Advanced", "மேம்பட்டவை")}</summary>
                    <label class="fld">
                        <span>{move || st.tx("Data repository", "தரவுக் களஞ்சியம்")}</span>
                        <input class="inp" autocomplete="off" spellcheck="false" prop:value=move || repo.get() on:input=move |ev| repo.set(event_target_value(&ev)) />
                    </label>
                </details>
                <div class="row-end">
                    <button type="submit" class="btn primary">{move || st.tx("Save & sync", "சேமித்து ஒத்திசை")}</button>
                </div>
            </form>

            <section class="card stack">
                <h2>{move || st.tx("Add another organizer", "மற்றொரு ஒருங்கிணைப்பாளரைச் சேர்")}</h2>
                <p class="muted">
                    {move || st.tx(
                        "Send them a setup link: it opens the app with the access key and this FPO filled in. Anyone with the link can see and change farmer details, so send it only to organizers, one to one.",
                        "அமைவு இணைப்பை அனுப்பவும்: அது அணுகல் சாவி, இந்த FPO இரண்டையும் நிரப்பிச் செயலியைத் திறக்கும். இணைப்பு உள்ள எவரும் விவசாயிகளின் விவரங்களைப் பார்க்கவும் மாற்றவும் முடியும்; எனவே ஒருங்கிணைப்பாளர்களுக்கு மட்டும் தனித்தனியாக அனுப்பவும்.",
                    )}
                </p>
                <div class="btnrow">
                    <button type="button" class="btn" on:click=share_link>
                        {icon("share")}
                        {move || st.tx("Share setup link", "அமைவு இணைப்பைப் பகிர்")}
                    </button>
                    <button type="button" class="btn ghost" on:click=copy_link>
                        {move || st.tx("Copy", "நகலெடு")}
                    </button>
                </div>
            </section>

            <section class="card stack">
                <h2>{move || st.tx("Data", "தரவு")}</h2>
                <p class="muted">
                    {move || st.tx(
                        "Attendance and minutes are saved on this phone first and sent to the private data repository whenever there is internet.",
                        "வருகையும் கூட்டக் குறிப்பும் முதலில் இந்த கைபேசியில் சேமிக்கப்பட்டு, இணையம் கிடைக்கும்போது தனிப்பட்ட தரவுக் களஞ்சியத்திற்கு அனுப்பப்படும்.",
                    )}
                </p>
                <div class="btnrow">
                    <button type="button" class="btn" on:click=export_all>
                        {icon("download")}
                        {move || st.tx("Attendance (CSV)", "வருகை (CSV)")}
                    </button>
                    <button type="button" class="btn" on:click=export_minutes>
                        {icon("download")}
                        {move || st.tx("Minutes (CSV)", "கூட்டக் குறிப்பு (CSV)")}
                    </button>
                </div>
            </section>
            <p class="muted version">{move || st.tx("App version", "செயலி பதிப்பு")} " " {APP_VERSION}</p>
        </main>
    }
}
