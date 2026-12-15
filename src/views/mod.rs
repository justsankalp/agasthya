use leptos::prelude::*;
use std::sync::Arc;

use crate::i18n::Lang;
use crate::model::short_fig;
use crate::search::Idx;
use crate::state::{use_st, AppState, Dialog, Route, SyncState};

mod farmers;
mod home;
mod meeting;
mod minutes;
mod modals;
mod settings;
mod setup;
pub use settings::APP_VERSION;

pub fn svg(name: &str) -> &'static str {
    match name {
        "plus" => r#"<svg viewBox="0 0 24 24"><path d="M12 5v14M5 12h14"/></svg>"#,
        "back" => r#"<svg viewBox="0 0 24 24"><path d="M15 18l-6-6 6-6"/></svg>"#,
        "search" => r#"<svg viewBox="0 0 24 24"><circle cx="11" cy="11" r="7"/><path d="M20 20l-3.5-3.5"/></svg>"#,
        "userplus" => r#"<svg viewBox="0 0 24 24"><circle cx="9" cy="8" r="4"/><path d="M2 21c0-3.9 3.1-7 7-7s7 3.1 7 7M19 8v6M16 11h6"/></svg>"#,
        "check" => r#"<svg viewBox="0 0 24 24"><path d="M5 12.5l4.5 4.5L19 7.5"/></svg>"#,
        "x" => r#"<svg viewBox="0 0 24 24"><path d="M6 6l12 12M18 6L6 18"/></svg>"#,
        "download" => r#"<svg viewBox="0 0 24 24"><path d="M12 4v11M7 10l5 5 5-5M5 20h14"/></svg>"#,
        "trash" => r#"<svg viewBox="0 0 24 24"><path d="M4 7h16M10 11v6M14 11v6M6 7l1 13h10l1-13M9 7V4h6v3"/></svg>"#,
        "leaf" => r#"<svg viewBox="0 0 24 24"><path d="M5 19c0-8 5-14 15-14 0 10-6 15-14 15"/><path d="M5 19c3-4 6-6 10-8"/></svg>"#,
        "phone" => r#"<svg viewBox="0 0 24 24"><path d="M5 4h4l2 5-2.5 1.5a11 11 0 0 0 5 5L15 13l5 2v4a2 2 0 0 1-2 2A16 16 0 0 1 3 6a2 2 0 0 1 2-2"/></svg>"#,
        "sync" => r#"<svg viewBox="0 0 24 24"><path d="M20 11a8 8 0 0 0-14.3-4.9L4 8M4 4v4h4M4 13a8 8 0 0 0 14.3 4.9L20 16M20 20v-4h-4"/></svg>"#,
        "cloudoff" => r#"<svg viewBox="0 0 24 24"><path d="M3 3l18 18M8 8a5 5 0 0 0-1 9.9h10.5M14.5 7.2A5.5 5.5 0 0 1 22 12a4 4 0 0 1-1.7 3.3"/></svg>"#,
        "share" => r#"<svg viewBox="0 0 24 24"><circle cx="18" cy="5" r="2.5"/><circle cx="6" cy="12" r="2.5"/><circle cx="18" cy="19" r="2.5"/><path d="M8.2 10.8l7.6-4.5M8.2 13.2l7.6 4.5"/></svg>"#,
        "print" => r#"<svg viewBox="0 0 24 24"><path d="M7 9V3h10v6M7 17H4v-7h16v7h-3M7 14h10v7H7z"/></svg>"#,
        "notes" => r#"<svg viewBox="0 0 24 24"><path d="M6 3h9l4 4v14H6zM14 3v5h5M9 12h7M9 16h7"/></svg>"#,
        "lock" => r#"<svg viewBox="0 0 24 24"><rect x="5" y="11" width="14" height="10" rx="2"/><path d="M8 11V8a4 4 0 0 1 8 0v3"/></svg>"#,
        _ => "",
    }
}

pub fn icon(name: &'static str) -> impl IntoView {
    view! { <span class="ic" aria-hidden="true" inner_html=svg(name)></span> }
}

#[component]
pub fn App() -> impl IntoView {
    let st = AppState::new();
    provide_context(st);

    std::mem::forget(window_event_listener(leptos::ev::hashchange, move |_| st.route.set(Route::from_hash())));
    std::mem::forget(window_event_listener(leptos::ev::keydown, move |ev| {
        if ev.key() == "Escape" {
            st.dialog.set(None);
        }
    }));
    // any navigation closes an open sheet and scrolls to top
    Effect::new(move |_| {
        st.route.track();
        st.dialog.set(None);
        window().scroll_to_with_x_and_y(0.0, 0.0);
    });
    Effect::new(move |_| {
        let code = st.lang().code();
        if let Some(el) = document().document_element() {
            let _ = el.set_attribute("lang", code);
        }
    });
    crate::sync::init(st);

    // setup steps: who + access key, then which FPO, then its member list must be on the phone
    let stage = Memo::new(move |_| {
        let (no_name, no_key, chosen) =
            st.settings.with(|s| (s.organizer.trim().is_empty(), s.token.trim().is_empty(), s.fpo_chosen));
        if no_name || no_key {
            0
        } else if st.fpo_id().is_empty() || !chosen || (st.picking_fpo.get() && !st.locked()) {
            1
        } else if st.roster.with(|r| r.is_empty()) {
            2
        } else {
            3
        }
    });

    view! {
        {move || match stage.get() {
            0 => view! { <setup::Welcome /> }.into_any(),
            1 => view! { <setup::PickFpo /> }.into_any(),
            2 => view! { <setup::Loading /> }.into_any(),
            _ => match st.route.get() {
                Route::Home => view! { <home::Home /> }.into_any(),
                Route::Meeting(id) => view! { <meeting::MeetingView id=id /> }.into_any(),
                Route::Minutes(id) => view! { <minutes::MinutesView id=id /> }.into_any(),
                Route::Farmers => view! { <farmers::Farmers /> }.into_any(),
                Route::Settings => view! { <settings::SettingsView /> }.into_any(),
            },
        }}
        <modals::ModalHost />
        <ToastHost />
    }
}

#[component]
pub fn Topbar(active: &'static str) -> impl IntoView {
    let st = use_st();
    view! {
        <header class="topbar">
            <div class="wrap topbar-in">
                <a class="brand" href="#/">
                    <span class="logo">{icon("leaf")}</span>
                    <span class="brand-t">
                        <b>{move || format!("{} FPO", st.fpo_name())}</b>
                        <small>
                            {move || {
                                let c = st.fpo_info().map(|f| f.cluster).unwrap_or_default();
                                format!("{c} · {}", st.tx("FIG meetings", "FIG கூட்டங்கள்"))
                            }}
                        </small>
                    </span>
                </a>
                <div class="top-r">
                    <SyncChip />
                    <LangToggle />
                </div>
            </div>
            <nav class="wrap tabs" aria-label="Main">
                <a href="#/" class:on=move || active == "home">{move || st.tx("Dashboard", "முகப்பு")}</a>
                <a href="#/farmers" class:on=move || active == "farmers">{move || st.tx("Farmers", "விவசாயிகள்")}</a>
                <a href="#/settings" class:on=move || active == "settings">{move || st.tx("Settings", "அமைப்புகள்")}</a>
            </nav>
        </header>
    }
}

#[component]
pub fn LangToggle() -> impl IntoView {
    let st = use_st();
    // English plus the FPO's own language (Kannada for NABARD-2, Tamil otherwise); all three before an FPO is chosen
    let options = move || match st.local_lang() {
        Some(local) => vec![Lang::En, local],
        None => vec![Lang::En, Lang::Ta, Lang::Kn],
    };
    view! {
        <div class="lang" role="group" aria-label="Language / மொழி / ಭಾಷೆ">
            {move || {
                options()
                    .into_iter()
                    .map(|l| {
                        view! {
                            <button
                                type="button"
                                lang=l.code()
                                aria-pressed=move || (st.lang() == l).to_string()
                                on:click=move |_| st.settings.update(|s| s.lang = l)
                            >
                                {l.native()}
                            </button>
                        }
                    })
                    .collect_view()
            }}
        </div>
    }
}

#[component]
pub fn SyncChip() -> impl IntoView {
    let st = use_st();
    let label = move || {
        let pend = st.pending_count();
        let pending = st.pick(format!("{pend} to sync"), format!("{pend} நிலுவையில்"), format!("{pend} ಬಾಕಿ"));
        match st.sync.get() {
            SyncState::NoKey => st.tx("Sync off", "ஒத்திசைவு இல்லை").to_string(),
            SyncState::Syncing => st.tx("Syncing…", "ஒத்திசைக்கிறது…").to_string(),
            SyncState::Offline if pend > 0 => format!("{} · {pending}", st.tx("Offline", "இணையம் இல்லை")),
            SyncState::Offline => st.tx("Offline", "இணையம் இல்லை").to_string(),
            SyncState::Error(_) => st.tx("Sync failed", "ஒத்திசைவு தோல்வி").to_string(),
            SyncState::Done if pend > 0 => pending,
            SyncState::Done => st.tx("Synced", "ஒத்திசைந்தது").to_string(),
        }
    };
    let kind = move || match st.sync.get() {
        SyncState::NoKey => "sync off",
        SyncState::Syncing => "sync busy",
        SyncState::Offline => "sync warn",
        SyncState::Error(_) => "sync err",
        SyncState::Done if st.pending_count() > 0 => "sync warn",
        SyncState::Done => "sync ok",
    };
    let ic = move || match st.sync.get() {
        SyncState::Offline | SyncState::NoKey => icon("cloudoff").into_any(),
        _ => icon("sync").into_any(),
    };
    let click = move |_| match st.sync.get_untracked() {
        SyncState::NoKey | SyncState::Error(_) => crate::util::set_hash("#/settings"),
        _ => crate::sync::request(st),
    };
    view! {
        <button type="button" class=kind on:click=click title=move || st.tx("Tap to sync now", "இப்போது ஒத்திசைக்கத் தொடவும்")>
            {ic}
            <span>{label}</span>
        </button>
    }
}

#[component]
fn ToastHost() -> impl IntoView {
    let st = use_st();
    view! {
        <div class="toast-wrap" role="status" aria-live="polite">
            {move || {
                st.toast.get().map(|t| {
                    let undo = t.undo.clone();
                    view! {
                        <div class="toast">
                            <span>{t.msg.clone()}</span>
                            {undo.map(|u| {
                                view! {
                                    <button type="button" on:click=move |_| {
                                        st.set_present(&u.meeting, &u.farmer, u.present);
                                        st.toast.set(None);
                                    }>{move || st.tx("Undo", "செயல்தவிர்")}</button>
                                }
                            })}
                        </div>
                    }
                })
            }}
        </div>
    }
}

/// Folio as shown to people: pending farmers show "S – pending"; a blank folio in the register shows "—".
pub fn folio_label(st: AppState, x: &Idx) -> String {
    if x.f.pending {
        format!("{} – {}", x.f.folio_letter(), st.tx("pending", "நிலுவை"))
    } else if x.f.folio().is_empty() {
        "—".into()
    } else {
        x.f.folio().to_string()
    }
}

/// One tappable farmer row.
#[component]
pub fn FarmerRow(
    x: Arc<Idx>,
    on_click: Callback<String>,
    #[prop(default = false)] present: bool,
    #[prop(default = true)] check: bool,
    #[prop(default = false)] show_fig: bool,
    #[prop(default = None)] right: Option<String>,
) -> impl IntoView {
    let st = use_st();
    let f = &x.f;
    let id = f.id.clone();
    let last4 = f.phones.first().filter(|p| p.len() >= 4).map(|p| format!("••{}", &p[p.len() - 4..]));
    let folio = folio_label(st, &x);
    let sub = [
        (!f.father.is_empty()).then(|| format!("c/o {}", f.father)),
        (!f.village.is_empty()).then(|| f.village.clone()),
        (folio != "—").then_some(folio),
        last4,
    ]
    .into_iter()
    .flatten()
    .collect::<Vec<_>>()
    .join(" · ");
    let is_new = f.is_new;
    let fig = short_fig(&f.fig).to_string();
    view! {
        <button
            type="button"
            class="frow"
            class:on=present
            aria-pressed=check.then(|| present.to_string())
            on:click=move |_| on_click.run(id.clone())
        >
            {check.then(|| view! { <span class="check" aria-hidden="true" inner_html=svg("check")></span> })}
            <span class="fmain">
                <span class="fname">
                    {f.name.clone()}
                    {is_new.then(|| view! { <span class="tag">{move || st.tx("New", "புதியவர்")}</span> })}
                    {(show_fig && !fig.is_empty()).then(|| view! { <span class="fig-tag">{fig}</span> })}
                </span>
                <span class="fsub">{sub}</span>
            </span>
            {right.map(|r| view! { <span class="fstate">{r}</span> })}
        </button>
    }
}

pub fn open_dialog(st: AppState, d: Dialog) {
    st.dialog.set(Some(d));
}
