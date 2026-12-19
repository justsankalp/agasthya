use leptos::prelude::*;

use super::{icon, LangToggle, Topbar};
use crate::i18n::{fmt_date, pick};
use crate::model::DEFAULT_REPO;
use crate::state::{use_st, SyncState};
use crate::util::{self, download, today};

/// Set by the deploy workflow (short commit id); "dev" for local builds.
pub const APP_VERSION: &str = match option_env!("APP_VERSION") {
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
    // which FPO a new organizer's setup link is for (the coordinator can pick any)
    let link_fpo = RwSignal::new(st.fpo_id());
    let unlock_key = RwSignal::new(String::new());
    let unlock = move |_| {
        if st.unlock_fpos(&unlock_key.get_untracked()) {
            unlock_key.set(String::new());
            st.notify(st.tx("All FPOs unlocked on this phone", "இந்த கைபேசியில் அனைத்து FPO-களும் திறக்கப்பட்டன").to_string(), None);
        } else {
            st.notify(st.tx("That is not this phone's access key", "இது இந்த கைபேசியின் அணுகல் சாவி அல்ல").to_string(), None);
        }
    };
    let all_link = move || !st.locked() && link_fpo.get() == crate::model::ALL_FPOS;
    let link_fpo_name = move || {
        let id = if st.locked() { st.fpo_id() } else { link_fpo.get_untracked() };
        st.fpos.with_untracked(|v| v.iter().find(|f| f.id == id).map(|f| f.name.clone())).unwrap_or_else(|| st.fpo_name())
    };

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
        // an organizer's phone can only invite people to its own FPO
        let fpo = if st.locked() { st.fpo_id() } else { link_fpo.get_untracked() };
        format!("{origin}{path}#join={}", crate::model::encode_invite(&token, &fpo))
    };
    let share_link = move |_| {
        let (fpo, link) = (link_fpo_name(), setup_link());
        let msg = if link_fpo.get_untracked() == crate::model::ALL_FPOS && !st.locked() {
            st.pick(
                format!("FIG meetings app – master organizer, all FPOs.\nOpen this link and enter your name (please don't forward it):\n{link}"),
                format!("FIG கூட்டங்கள் செயலி – தலைமை ஒருங்கிணைப்பாளர், அனைத்து FPO-களும்.\nஇந்த இணைப்பைத் திறந்து உங்கள் பெயரை உள்ளிடவும் (வேறு யாருடனும் பகிர வேண்டாம்):\n{link}"),
                format!("FIG ಸಭೆಗಳ ಆ್ಯಪ್ – ಮುಖ್ಯ ಸಂಘಟಕರು, ಎಲ್ಲಾ FPO ಗಳು.\nಈ ಲಿಂಕ್ ತೆರೆದು ನಿಮ್ಮ ಹೆಸರನ್ನು ನಮೂದಿಸಿ (ಬೇರೆಯವರಿಗೆ ಕಳುಹಿಸಬೇಡಿ):\n{link}"),
            )
        } else {
            st.pick(
            format!("FIG meetings app – {fpo} FPO.\nOpen this link and enter your name (please don't forward it):\n{link}"),
            format!("FIG கூட்டங்கள் செயலி – {fpo} FPO.\nஇந்த இணைப்பைத் திறந்து உங்கள் பெயரை உள்ளிடவும் (வேறு யாருடனும் பகிர வேண்டாம்):\n{link}"),
            format!("FIG ಸಭೆಗಳ ಆ್ಯಪ್ – {fpo} FPO.\nಈ ಲಿಂಕ್ ತೆರೆದು ನಿಮ್ಮ ಹೆಸರನ್ನು ನಮೂದಿಸಿ (ಬೇರೆಯವರಿಗೆ ಕಳುಹಿಸಬೇಡಿ):\n{link}"),
            )
        };
        util::share_text("FIG meetings", &msg);
    };
    // the master organizers' read-only view of all FPOs (…/master/), opened with the key filled in
    let master_link = move || {
        let w = window();
        let (origin, path) = (w.location().origin().unwrap_or_default(), w.location().pathname().unwrap_or_default());
        let token = st.settings.with_untracked(|s| s.token.clone());
        format!("{origin}{path}master/#view={}", crate::model::encode_invite(&token, crate::model::ALL_FPOS))
    };
    let share_master = move |_| {
        let link = master_link();
        util::share_text(
            "FIG meetings – master view",
            &format!("FIG meetings – master view of all FPOs (read only).\nOpen this link on your phone or computer (please don't forward it):\n{link}"),
        );
    };
    let copy_master = move |_| {
        let ok = util::copy_text(&master_link());
        st.notify(if ok { st.tx("Link copied", "இணைப்பு நகலெடுக்கப்பட்டது") } else { st.tx("Could not copy", "நகலெடுக்க முடியவில்லை") }.to_string(), None);
    };
    // one organizer setup link per FPO, as a sheet the coordinator can hand out row by row
    let links_sheet = move |_| {
        let w = window();
        let (origin, path) = (w.location().origin().unwrap_or_default(), w.location().pathname().unwrap_or_default());
        let token = st.settings.with_untracked(|s| s.token.clone());
        let mut out = String::from("\u{feff}Cluster,FPO,Farmers,FIGs,Setup link,Message to send\r\n");
        for f in st.fpos.get_untracked() {
            let link = format!("{origin}{path}#join={}", crate::model::encode_invite(&token, &f.id));
            let msg = format!("FIG meetings app – {} FPO. Open this link and enter your name (please don't forward it): {link}", f.name);
            let row = [f.cluster.clone(), f.name.clone(), f.farmers.to_string(), f.figs.to_string(), link, msg];
            out.push_str(&row.iter().map(|v| util::csv_cell(v)).collect::<Vec<_>>().join(","));
            out.push_str("\r\n");
        }
        download(&format!("fpo-setup-links-{}.csv", today()), &out, "text/csv;charset=utf-8");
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
                    <Show when=move || !st.locked()>
                        <button type="button" class="btn sm" on:click=move |_| st.picking_fpo.set(true)>
                            {move || st.tx("Change FPO", "FPO-வை மாற்று")}
                        </button>
                    </Show>
                </div>
                <Show when=move || st.locked()>
                    <p class="muted">
                        {move || st.tx(
                            "This phone was set up with a setup link and works with this FPO only.",
                            "இந்த கைபேசி அமைவு இணைப்பின் மூலம் அமைக்கப்பட்டது; இந்த FPO-வுடன் மட்டுமே செயல்படும்.",
                        )}
                    </p>
                </Show>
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
                <Show
                    when=move || !st.locked()
                    fallback=move || {
                        view! {
                            <details class="adv">
                                <summary>{move || st.tx("Coordinator", "தலைமை ஒருங்கிணைப்பாளர்")}</summary>
                                <p class="muted">
                                    {move || st.tx(
                                        "To use all FPOs on this phone, enter the access key.",
                                        "இந்த கைபேசியில் அனைத்து FPO-களையும் பயன்படுத்த, அணுகல் சாவியை உள்ளிடவும்.",
                                    )}
                                </p>
                                <div class="inp-row">
                                    <input
                                        class="inp"
                                        type="password"
                                        autocomplete="off"
                                        spellcheck="false"
                                        aria-label=move || st.tx("Access key", "அணுகல் சாவி")
                                        prop:value=move || unlock_key.get()
                                        on:input=move |ev| unlock_key.set(event_target_value(&ev))
                                    />
                                    <button type="button" class="btn" on:click=unlock>
                                        {move || st.tx("Unlock", "திற")}
                                    </button>
                                </div>
                            </details>
                        }
                    }
                >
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
                </Show>
                <Show when=move || !st.locked()>
                    <div class="row-end">
                        <button type="submit" class="btn primary">{move || st.tx("Save & sync", "சேமித்து ஒத்திசை")}</button>
                    </div>
                </Show>
            </form>

            <section class="card stack">
                <h2>{move || st.tx("Add another organizer", "மற்றொரு ஒருங்கிணைப்பாளரைச் சேர்")}</h2>
                <Show when=move || !st.locked()>
                    <label class="fld">
                        <span>{move || st.tx("Link for which FPO", "எந்த FPO-வுக்கான இணைப்பு")}</span>
                        <select class="inp" on:change=move |ev| link_fpo.set(event_target_value(&ev))>
                            <option value=crate::model::ALL_FPOS selected=move || link_fpo.get_untracked() == crate::model::ALL_FPOS>
                                {move || st.tx("All FPOs (master organizer)", "அனைத்து FPO-களும் (தலைமை ஒருங்கிணைப்பாளர்)")}
                            </option>
                            {move || {
                                let cur = link_fpo.get_untracked();
                                st.fpos
                                    .get()
                                    .into_iter()
                                    .map(|f| {
                                        let sel = f.id == cur;
                                        view! { <option value=f.id.clone() selected=sel>{format!("{} · {}", f.name, f.cluster)}</option> }
                                    })
                                    .collect_view()
                            }}
                        </select>
                    </label>
                </Show>
                <Show when=all_link>
                    <p class="warnline">
                        {move || st.tx(
                            "This link opens ALL FPOs and lets the phone switch between them. Send it only to master organizers. It also unlocks a phone that was locked to one FPO, for example after testing an organizer's link.",
                            "இந்த இணைப்பு அனைத்து FPO-களையும் திறக்கும்; கைபேசி அவற்றுக்கிடையே மாறலாம். தலைமை ஒருங்கிணைப்பாளர்களுக்கு மட்டும் அனுப்பவும். ஒரு FPO-வில் பூட்டப்பட்ட கைபேசியையும் (உதா. ஒருங்கிணைப்பாளர் இணைப்பைச் சோதித்த பிறகு) இது திறக்கும்.",
                        )}
                    </p>
                </Show>
                <p class="muted" class:hidden=all_link>
                    {move || st.tx(
                        "Send them a setup link. Their phone will work with this one FPO only, and they cannot switch to other FPOs. Anyone with the link can see and change this FPO's farmer details, so send it only to organizers, one to one.",
                        "அமைவு இணைப்பை அனுப்பவும். அவர்களின் கைபேசி இந்த ஒரு FPO-வுடன் மட்டுமே செயல்படும்; பிற FPO-களுக்கு மாற முடியாது. இணைப்பு உள்ள எவரும் இந்த FPO-வின் விவசாயிகள் விவரங்களைப் பார்க்கவும் மாற்றவும் முடியும்; எனவே ஒருங்கிணைப்பாளர்களுக்கு மட்டும் தனித்தனியாக அனுப்பவும்.",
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
                <Show when=move || !st.locked()>
                    <div class="btnrow">
                        <button type="button" class="btn" on:click=links_sheet>
                            {icon("download")}
                            {move || st.tx("Links for every FPO (sheet)", "ஒவ்வொரு FPO-வுக்கும் இணைப்புகள் (தாள்)")}
                        </button>
                    </div>
                    <span class="hint">
                        {move || st.tx(
                            "One setup link per FPO, each locked to its FPO. Every link opens that FPO's farmer details, so keep the sheet private and send each FPO only its own row.",
                            "ஒவ்வொரு FPO-வுக்கும் ஒரு அமைவு இணைப்பு; ஒவ்வொன்றும் அதன் FPO-வில் பூட்டப்பட்டது. ஒவ்வொரு இணைப்பும் அந்த FPO-வின் விவசாயிகள் விவரங்களைத் திறக்கும்; எனவே தாளைத் தனிப்பட்டதாக வைத்து, ஒவ்வொரு FPO-வுக்கும் அதன் வரியை மட்டும் அனுப்பவும்.",
                        )}
                    </span>
                </Show>
            </section>

            <Show when=move || !st.locked()>
                <section class="card stack">
                    <h2>{move || st.tx("Master view (read only)", "முதன்மைப் பார்வை (படிக்க மட்டும்)")}</h2>
                    <p class="muted">
                        {move || st.tx(
                            "A separate page that shows every FPO's meetings, attendance, minutes and action items, without any way to change them. Send the link to master organizers.",
                            "ஒவ்வொரு FPO-வின் கூட்டங்கள், வருகை, கூட்டக் குறிப்பு, செயல் பணிகள் அனைத்தையும் காட்டும் தனிப் பக்கம்; எதையும் மாற்ற இயலாது. இணைப்பைத் தலைமை ஒருங்கிணைப்பாளர்களுக்கு அனுப்பவும்.",
                        )}
                    </p>
                    <div class="btnrow">
                        <button type="button" class="btn" on:click=share_master>
                            {icon("share")}
                            {move || st.tx("Share master view link", "முதன்மைப் பார்வை இணைப்பைப் பகிர்")}
                        </button>
                        <button type="button" class="btn ghost" on:click=copy_master>
                            {move || st.tx("Copy", "நகலெடு")}
                        </button>
                        <a class="btn ghost" href="master/" target="_blank" rel="noopener">
                            {move || st.tx("Open page", "பக்கத்தைத் திற")}
                        </a>
                    </div>
                </section>
            </Show>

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
