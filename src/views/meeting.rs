use leptos::html;
use leptos::prelude::*;
use std::sync::Arc;

use super::{icon, open_dialog, FarmerRow};
use crate::i18n::{fmt_date, topic_label};
use crate::model::Meeting;
use crate::search::{search, Idx};
use crate::state::{use_st, Dialog, Undo};
use crate::util::{self, csv_cell, download};

#[component]
pub fn MeetingView(id: String) -> impl IntoView {
    let st = use_st();
    let mid = StoredValue::new(id);
    let meeting = Memo::new(move |_| st.meetings.with(|ms| ms.iter().find(|m| m.id == mid.get_value() && !m.deleted).cloned()));
    let q = st.meeting_q;
    q.set(String::new());
    let input = NodeRef::<html::Input>::new();
    let focus = move || {
        if let Some(el) = input.get_untracked() {
            let _ = el.focus();
        }
    };
    let fine_pointer = window().match_media("(pointer: fine)").ok().flatten().is_some_and(|m| m.matches());
    Effect::new(move |_| {
        if let Some(el) = input.get() {
            if fine_pointer {
                let _ = el.focus();
            }
        }
    });

    let hits = Memo::new(move |_| {
        let qv = q.get();
        st.dir.with(|d| search(&d.all, &qv, 25))
    });

    let name_of = move |fid: &str| st.dir.with_untracked(|d| d.name(fid));

    // tap in search results: mark present (never unmarks), clear search, ready for the next one
    let pick = Callback::new(move |fid: String| {
        let m = mid.get_value();
        q.set(String::new());
        let name = name_of(&fid);
        if st.is_present_untracked(&m, &fid) {
            st.notify(
                st.pick(format!("{name} is already marked present"), format!("{name}: ஏற்கனவே வருகை பதிவாகியுள்ளது"), format!("{name}: ಈಗಾಗಲೇ ಹಾಜರಿ ಗುರುತಿಸಲಾಗಿದೆ")),
                None,
            );
        } else {
            st.set_present(&m, &fid, true);
            let msg = st.pick(format!("Marked present: {name}"), format!("வருகை பதிவு: {name}"), format!("ಹಾಜರಿ ಗುರುತಿಸಲಾಗಿದೆ: {name}"));
            st.notify(msg, Some(Undo { meeting: m, farmer: fid, present: false }));
        }
        focus();
    });

    // tap in the member list: toggle
    let toggle = Callback::new(move |fid: String| {
        let m = mid.get_value();
        let was = st.is_present_untracked(&m, &fid);
        st.set_present(&m, &fid, !was);
        if was {
            let name = name_of(&fid);
            let msg = st.pick(format!("Unmarked: {name}"), format!("வருகை நீக்கப்பட்டது: {name}"), format!("ಹಾಜರಿ ತೆಗೆಯಲಾಗಿದೆ: {name}"));
            st.notify(msg, Some(Undo { meeting: m, farmer: fid, present: true }));
        }
    });

    let new_farmer = move |prefill: String| open_dialog(st, Dialog::NewFarmer { meeting: mid.get_value(), prefill });

    let on_key = move |ev: leptos::ev::KeyboardEvent| match ev.key().as_str() {
        "Enter" => {
            ev.prevent_default();
            if let Some(x) = hits.get_untracked().first() {
                pick.run(x.f.id.clone());
            } else if !q.get_untracked().trim().is_empty() {
                new_farmer(q.get_untracked().trim().to_string());
            }
        }
        "Escape" => q.set(String::new()),
        _ => {}
    };


    let results = move || {
        let qv = q.get();
        if qv.trim().is_empty() {
            return ().into_any();
        }
        let hs = hits.get();
        let m = meeting.get();
        let fig = m.as_ref().map(|m| m.fig.clone()).unwrap_or_default();
        let fpo = st.fpo_name();
        let head = match hs.len() {
            0 => st.tx("No farmer found", "விவசாயி கிடைக்கவில்லை").to_string(),
            25.. => st.pick(format!("Top 25 matches across {fpo}"), format!("{fpo}: முதல் 25 பொருத்தங்கள்"), format!("{fpo}: ಮೊದಲ 25 ಹೊಂದಾಣಿಕೆಗಳು")),
            1 => st.pick(format!("1 match across {fpo}"), format!("{fpo}: 1 பொருத்தம்"), format!("{fpo}: 1 ಹೊಂದಾಣಿಕೆ")),
            n => st.pick(format!("{n} matches across {fpo}"), format!("{fpo}: {n} பொருத்தம்"), format!("{fpo}: {n} ಹೊಂದಾಣಿಕೆಗಳು")),
        };
        let empty = hs.is_empty();
        let foot = if empty {
            let t = qv.trim();
            st.pick(format!("No one matches “{t}”."), format!("“{t}” யாருடனும் பொருந்தவில்லை."), format!("“{t}” ಯಾರಿಗೂ ಹೊಂದುತ್ತಿಲ್ಲ."))
        } else {
            st.tx("Not in the list?", "பட்டியலில் இல்லையா?").to_string()
        };
        let prefill = qv.trim().to_string();
        let rows = hs
            .iter()
            .map(|x| {
                let p = m.as_ref().is_some_and(|m| m.is_present(&x.f.id));
                view! {
                    <FarmerRow
                        x=x.clone()
                        on_click=pick
                        present=p
                        show_fig=x.f.fig != fig
                        right=p.then(|| st.tx("Present", "வந்துள்ளார்").to_string())
                    />
                }
            })
            .collect_view();
        view! {
            <div class="results">
                <div class="results-h">
                    <span>{head}</span>
                    {(!empty).then(|| {
                        view! {
                            <span class="hide-sm">
                                {st.tx("Tap to mark present · Enter picks the first", "தொட்டு வருகை பதியவும் · Enter = முதல் பெயர்")}
                            </span>
                        }
                    })}
                </div>
                {rows}
                <div class="results-f">
                    <span>{foot}</span>
                    <button type="button" class=if empty { "btn sm primary" } else { "btn sm" } on:click=move |_| new_farmer(prefill.clone())>
                        {icon("userplus")}
                        {st.tx("Register new farmer", "புதிய விவசாயியைப் பதிவு செய்")}
                    </button>
                </div>
            </div>
        }
        .into_any()
    };

    let members = move || {
        let Some(m) = meeting.get() else { return ().into_any() };
        let dir = st.dir.get();
        let list = dir.members(&m.fig);
        if list.is_empty() {
            return view! {
                <div class="empty">
                    <b>{st.tx("No members on record", "பதிவில் உறுப்பினர்கள் இல்லை")}</b>
                </div>
            }
            .into_any();
        }
        list.iter()
            .map(|x| view! { <FarmerRow x=x.clone() on_click=toggle present=m.is_present(&x.f.id) /> })
            .collect_view()
            .into_any()
    };
    let member_sum = move || {
        let Some(m) = meeting.get() else { return String::new() };
        let dir = st.dir.get();
        let list = dir.members(&m.fig);
        let n = list.iter().filter(|x| m.is_present(&x.f.id)).count();
        let total = list.len();
        st.pick(
            format!("{n} of {total} present · tap to mark"),
            format!("{total}-இல் {n} பேர் · குறிக்கத் தொடவும்"),
            format!("{total} ರಲ್ಲಿ {n} ಹಾಜರು · ಗುರುತಿಸಲು ಒತ್ತಿ"),
        )
    };

    let others = move || {
        let m = meeting.get()?;
        let dir = st.dir.get();
        let mut list: Vec<(String, Arc<Idx>)> = m
            .attendees
            .iter()
            .filter(|(_, a)| a.present)
            .filter_map(|(id, a)| dir.by_id.get(id).map(|x| (a.at.clone(), x.clone())))
            .filter(|(_, x)| x.f.fig != m.fig)
            .collect();
        if list.is_empty() {
            return None;
        }
        list.sort_by(|a, b| a.0.cmp(&b.0));
        Some(view! {
            <section class="sec">
                <div class="sec-h">
                    <h2>{move || st.tx("Also attended", "மேலும் வந்தவர்கள்")}</h2>
                    <span class="muted">{move || st.tx("Other FIGs & new farmers", "பிற FIG & புதிய விவசாயிகள்")}</span>
                </div>
                <div class="flist">
                    {list.into_iter().map(|(_, x)| view! { <FarmerRow x=x on_click=toggle present=true show_fig=true /> }).collect_view()}
                </div>
            </section>
        })
    };

    let export = move |_| {
        let Some(m) = meeting.get_untracked() else { return };
        let csv = attendance_csv(std::slice::from_ref(&m), st);
        download(&format!("{}-{}.csv", util::slug(&m.fig), m.date), &csv, "text/csv;charset=utf-8");
    };
    let delete = move |_| {
        let Some(m) = meeting.get_untracked() else { return };
        let lang = st.lang();
        let (d, g, n) = (fmt_date(lang, &m.date), &m.fig, m.count());
        let msg = crate::i18n::pick(
            lang,
            format!("Delete the {g} meeting on {d}?\n{n} attendance entries will be removed."),
            format!("{d} அன்று நடந்த {g} கூட்டத்தை நீக்கவா?\n{n} வருகைப் பதிவுகள் நீக்கப்படும்."),
            format!("{d} ರಂದು ನಡೆದ {g} ಸಭೆಯನ್ನು ಅಳಿಸಬೇಕೇ?\n{n} ಹಾಜರಾತಿ ದಾಖಲೆಗಳು ಅಳಿಸಲ್ಪಡುತ್ತವೆ."),
        );
        if util::confirm(&msg) {
            st.delete_meeting(&m.id);
            util::set_hash("#/");
            st.notify(st.tx("Meeting deleted", "கூட்டம் நீக்கப்பட்டது").to_string(), None);
        }
    };

    view! {
        <header class="mhead">
            <MeetingHead meeting=meeting tab="attendance" />
            <div class="wrap narrow msearch">
                <label class="search">
                    {icon("search")}
                    <input
                        node_ref=input
                        type="search"
                        enterkeyhint="search"
                        autocomplete="off"
                        spellcheck="false"
                        placeholder=move || st.tx("Search name, mobile no. or folio", "பெயர், கைபேசி எண் அல்லது ஃபோலியோ")
                        aria-label=move || st.tx("Search any farmer in this FPO", "இந்த FPO விவசாயியைத் தேடு")
                        prop:value=move || q.get()
                        on:input=move |ev| q.set(event_target_value(&ev))
                        on:keydown=on_key
                    />
                    <Show when=move || !q.get().is_empty()>
                        <button
                            type="button"
                            class="iconbtn"
                            aria-label=move || st.tx("Clear search", "தேடலை அழி")
                            on:click=move |_| {
                                q.set(String::new());
                                focus();
                            }
                        >
                            {icon("x")}
                        </button>
                    </Show>
                </label>
            </div>
        </header>
        <main class="wrap narrow">
            {results}
            <section class="sec">
                <div class="sec-h">
                    <h2>{move || st.tx("FIG members", "FIG உறுப்பினர்கள்")}</h2>
                    <span class="muted">{member_sum}</span>
                </div>
                <div class="flist">{members}</div>
            </section>
            {others}
            <div class="sec meta">
                <button type="button" class="btn sm" on:click=export>
                    {icon("download")}
                    {move || st.tx("Export this meeting", "இந்தக் கூட்டத்தைப் பதிவிறக்கு")}
                </button>
                <button type="button" class="btn sm danger" on:click=delete>
                    {icon("trash")}
                    {move || st.tx("Delete meeting", "கூட்டத்தை நீக்கு")}
                </button>
            </div>
        </main>
        <footer class="mfoot">
            <div class="wrap narrow mfoot-in">
                <button type="button" class="btn lg" on:click=move |_| new_farmer(String::new())>
                    {icon("userplus")}
                    {move || st.tx("New farmer", "புதிய விவசாயி")}
                </button>
                <a class="btn primary lg" href="#/">
                    {move || st.tx("Done", "முடிந்தது")}
                </a>
            </div>
        </footer>
    }
}

/// Top of both meeting screens: back, FIG + date, count, and the Attendance / Minutes tabs.
#[component]
pub fn MeetingHead(meeting: Memo<Option<Meeting>>, tab: &'static str) -> impl IntoView {
    let st = use_st();
    let title = move || meeting.with(|m| m.as_ref().map(|m| m.fig.clone()).unwrap_or_default());
    let subtitle = move || {
        let lang = st.lang();
        meeting.with(|m| {
            m.as_ref()
                .map(|m| {
                    let mut s = fmt_date(lang, &m.date);
                    if !m.topic.is_empty() {
                        s.push_str(" · ");
                        s.push_str(&topic_label(lang, &m.topic));
                    }
                    s
                })
                .unwrap_or_default()
        })
    };
    let count = move || meeting.with(|m| m.as_ref().map(|m| m.count()).unwrap_or(0));
    let id = move || meeting.with(|m| m.as_ref().map(|m| m.id.clone()).unwrap_or_default());
    let has_minutes = move || meeting.with(|m| m.as_ref().is_some_and(|m| m.minutes.has_content()));
    view! {
        <div class="wrap narrow mhead-in">
            <a class="iconbtn" href="#/" aria-label=move || st.tx("Back to dashboard", "முகப்புக்குத் திரும்பு")>
                {icon("back")}
            </a>
            <div class="mtitle">
                <h1>{title}</h1>
                <p>{subtitle}</p>
            </div>
            <div class="mcount" aria-live="polite">
                <b>{count}</b>
                <small>{move || st.tx("present", "வருகை")}</small>
            </div>
        </div>
        <nav class="wrap narrow mtabs" aria-label=move || st.tx("Meeting", "கூட்டம்")>
            <a href=move || format!("#/meeting/{}", id()) class:on=tab == "attendance" aria-current=(tab == "attendance").then_some("page")>
                {move || st.tx("Attendance", "வருகை")}
            </a>
            <a href=move || format!("#/meeting/{}/minutes", id()) class:on=tab == "minutes" aria-current=(tab == "minutes").then_some("page")>
                {move || st.tx("Minutes", "கூட்டக் குறிப்பு")}
                {move || has_minutes().then(|| view! { <span class="tabdot" aria-hidden="true"></span> })}
            </a>
        </nav>
    }
}

/// CSV of attendance (present only), English headers so it opens cleanly in Excel.
pub fn attendance_csv(meetings: &[Meeting], st: crate::state::AppState) -> String {
    let dir = st.dir.get_untracked();
    let mut out = String::from("\u{feff}meeting_date,meeting_fig,topic,folio_no,farmer_name,father_name,village,farmer_fig,mobile,new_farmer,marked_at,marked_by\r\n");
    let mut ms: Vec<&Meeting> = meetings.iter().filter(|m| !m.deleted).collect();
    ms.sort_by(|a, b| a.date.cmp(&b.date));
    for m in ms {
        for (fid, a) in m.attendees.iter().filter(|(_, a)| a.present) {
            let f = dir.by_id.get(fid).map(|x| x.f.clone()).unwrap_or_default();
            let folio = if f.pending { String::new() } else { f.folio().to_string() };
            let row = [
                m.date.as_str(),
                &m.fig,
                &m.topic,
                &folio,
                &f.name,
                &f.father,
                &f.village,
                &f.fig,
                &f.phones.join(" / "),
                if f.is_new { "yes" } else { "no" },
                &a.at,
                &a.by,
            ];
            out.push_str(&row.iter().map(|v| csv_cell(v)).collect::<Vec<_>>().join(","));
            out.push_str("\r\n");
        }
    }
    out
}
