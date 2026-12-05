//! Minutes of meeting: what was discussed, decisions, action items, next meeting.
//! Saved on the phone as you type and synced with the meeting, like attendance.
use leptos::prelude::*;
use std::sync::Arc;
use std::time::Duration;

use super::icon;
use super::meeting::MeetingHead;
use crate::i18n::{fmt_date, pick, topic_label, tr, Lang};
use crate::model::{ActionItem, Meeting, TOPICS};
use crate::search::Idx;
use crate::state::{use_st, AppState};
use crate::util::{self, csv_cell, today};

/// Present farmers, sorted by name.
fn attendees(st: AppState, m: &Meeting) -> Vec<Arc<Idx>> {
    let dir = st.dir.get_untracked();
    let mut v: Vec<Arc<Idx>> = m.present_ids().filter_map(|id| dir.by_id.get(id).cloned()).collect();
    v.sort_by_key(|x| x.f.name.to_lowercase());
    v
}

fn gender_split(list: &[Arc<Idx>]) -> (usize, usize) {
    let women = list.iter().filter(|x| x.f.gender == "F").count();
    (list.len() - women, women)
}

fn present_line(lang: Lang, n: usize, men: usize, women: usize) -> String {
    pick(
        lang,
        format!("{n} present ({men} men, {women} women)"),
        format!("{n} பேர் வருகை (ஆண் {men}, பெண் {women})"),
        format!("{n} ಹಾಜರು (ಪುರುಷರು {men}, ಮಹಿಳೆಯರು {women})"),
    )
}

/// Plain text for WhatsApp (*bold* works there).
fn share_text(st: AppState, m: &Meeting) -> String {
    let lang = st.lang();
    let w = |en: &'static str, ta: &'static str, kn: &'static str| pick(lang, en, ta, kn);
    let list = attendees(st, m);
    let (men, women) = gender_split(&list);
    let mn = &m.minutes;
    let mut t = String::new();
    t.push_str(&format!("*{} – {}*\n", w("Minutes", "கூட்டக் குறிப்பு", "ಸಭೆಯ ನಡಾವಳಿ"), m.fig));
    t.push_str(&format!("{} FPO · {}\n", st.fpo_name(), fmt_date(lang, &m.date)));
    if !m.topic.is_empty() {
        t.push_str(&format!("{}: {}\n", w("Topic", "தலைப்பு", "ವಿಷಯ"), topic_label(lang, &m.topic)));
    }
    t.push_str(&present_line(lang, list.len(), men, women));
    t.push('\n');
    for (label, body) in [(w("Discussed", "கலந்துரையாடல்", "ಚರ್ಚೆ"), &mn.discussion), (w("Decisions", "முடிவுகள்", "ನಿರ್ಧಾರಗಳು"), &mn.decisions)] {
        if !body.trim().is_empty() {
            t.push_str(&format!("\n*{label}*\n{}\n", body.trim()));
        }
    }
    let acts: Vec<&ActionItem> = mn.live_actions().collect();
    if !acts.is_empty() {
        t.push_str(&format!("\n*{}*\n", w("Action items", "செயல்கள்", "ಮಾಡಬೇಕಾದ ಕೆಲಸಗಳು")));
        for (i, a) in acts.iter().enumerate() {
            let mut line = format!("{}. {}", i + 1, a.text);
            if !a.who.is_empty() {
                line.push_str(&format!(" – {}", a.who));
            }
            if !a.due.is_empty() {
                let d = fmt_date(lang, &a.due);
                line.push_str(&pick(lang, format!(", by {d}"), format!(", {d} க்குள்"), format!(", {d} ರೊಳಗೆ")));
            }
            if a.done {
                line.push_str(" ✓");
            }
            t.push_str(&line);
            t.push('\n');
        }
    }
    if !mn.next_date.is_empty() {
        t.push_str(&format!("\n{}: {}\n", w("Next meeting", "அடுத்த கூட்டம்", "ಮುಂದಿನ ಸಭೆ"), fmt_date(lang, &mn.next_date)));
    }
    let by = if mn.by.is_empty() { &m.created_by } else { &mn.by };
    if !by.is_empty() {
        t.push_str(&format!("{}: {by}\n", w("Recorded by", "பதிவு செய்தவர்", "ದಾಖಲಿಸಿದವರು")));
    }
    t
}

#[component]
pub fn MinutesView(id: String) -> impl IntoView {
    let st = use_st();
    let mid = StoredValue::new(id);
    let meeting = Memo::new(move |_| st.meetings.with(|ms| ms.iter().find(|m| m.id == mid.get_value() && !m.deleted).cloned()));

    if meeting.get_untracked().is_none() {
        return view! {
            <main class="wrap narrow">
                <div class="empty">
                    <b>{move || st.tx("Meeting not found", "கூட்டம் கிடைக்கவில்லை")}</b>
                    <a class="btn" href="#/">{move || st.tx("Back to dashboard", "முகப்புக்குத் திரும்பு")}</a>
                </div>
            </main>
        }
        .into_any();
    }

    /* ----- text fields: typed into drafts, saved ~0.7 s after typing stops and when leaving the box ----- */
    let init = meeting.get_untracked().map(|m| m.minutes).unwrap_or_default();
    let discussion = RwSignal::new(init.discussion);
    let decisions = RwSignal::new(init.decisions);
    let editing = RwSignal::new(false);
    let gen = StoredValue::new(0u64);
    // may run from a timer after the screen has closed: then its signals are gone and there is
    // nothing left to save (leaving the text box already saved it), so every read is a `try_`
    let commit = move || {
        let (Some(d), Some(c), Some(id)) = (discussion.try_get_untracked(), decisions.try_get_untracked(), mid.try_get_value()) else { return };
        let same = meeting.try_with_untracked(|m| m.as_ref().is_some_and(|m| m.minutes.discussion == d && m.minutes.decisions == c)).unwrap_or(true);
        if !same {
            st.set_minutes_text(&id, |mn| {
                mn.discussion = d;
                mn.decisions = c;
            });
        }
    };
    let schedule = move || {
        let g = gen.get_value() + 1;
        gen.set_value(g);
        set_timeout(
            move || {
                if gen.try_get_value() == Some(g) {
                    commit();
                }
            },
            Duration::from_millis(700),
        );
    };
    // minutes edited on another phone arrive by sync: show them unless someone is typing here
    Effect::new(move |_| {
        let remote = meeting.with(|m| m.as_ref().map(|m| (m.minutes.discussion.clone(), m.minutes.decisions.clone())));
        if let Some((d, c)) = remote {
            if !editing.get_untracked() && gen.get_value() == 0 {
                discussion.set(d);
                decisions.set(c);
            }
        }
    });
    let text_box = move |sig: RwSignal<String>, rows: u32, ph_en: &'static str, ph_ta: &'static str| {
        view! {
            <textarea
                class="inp ta"
                rows=rows
                placeholder=move || st.tx(ph_en, ph_ta)
                prop:value=move || sig.get()
                on:input=move |ev| {
                    sig.set(event_target_value(&ev));
                    schedule();
                }
                on:focus=move |_| editing.set(true)
                on:blur=move |_| {
                    editing.set(false);
                    commit();
                    gen.set_value(0);
                }
            ></textarea>
        }
    };

    /* ----- topic ----- */
    let topic_now = move || meeting.with(|m| m.as_ref().map(|m| m.topic.clone()).unwrap_or_default());
    let custom = RwSignal::new(if TOPICS.contains(&topic_now().as_str()) { String::new() } else { topic_now() });
    let set_topic = move |t: String| st.set_topic(&mid.get_value(), t);

    /* ----- action items ----- */
    let new_text = RwSignal::new(String::new());
    let new_who = RwSignal::new(String::new());
    let new_due = RwSignal::new(String::new());
    let add_action = move |ev: leptos::ev::SubmitEvent| {
        ev.prevent_default();
        let text = new_text.get_untracked().trim().to_string();
        if text.is_empty() {
            return;
        }
        st.put_action(
            &mid.get_value(),
            ActionItem { id: util::uid(), text, who: new_who.get_untracked().trim().to_string(), due: new_due.get_untracked(), ..Default::default() },
        );
        new_text.set(String::new());
        new_who.set(String::new());
        new_due.set(String::new());
    };
    let actions_list = move || {
        let m = meeting.get()?;
        let lang = st.lang();
        let today = today();
        let items: Vec<ActionItem> = m.minutes.live_actions().cloned().collect();
        if items.is_empty() {
            return None;
        }
        Some(
            items
                .into_iter()
                .map(|a| {
                    let late = !a.done && !a.due.is_empty() && a.due < today;
                    let meta = [
                        (!a.who.is_empty()).then(|| a.who.clone()),
                        (!a.due.is_empty()).then(|| {
                            let d = fmt_date(lang, &a.due);
                            pick(lang, format!("by {d}"), format!("{d} க்குள்"), format!("{d} ರೊಳಗೆ"))
                        }),
                    ]
                    .into_iter()
                    .flatten()
                    .collect::<Vec<_>>()
                    .join(" · ");
                    let (a1, a2) = (a.clone(), a.clone());
                    view! {
                        <div class="aitem" class:done=a.done class:late=late>
                            <button
                                type="button"
                                class="acheck"
                                aria-pressed=a.done.to_string()
                                aria-label=move || st.tx("Done", "முடிந்தது")
                                on:click=move |_| st.put_action(&mid.get_value(), ActionItem { done: !a1.done, ..a1.clone() })
                                inner_html=super::svg("check")
                            ></button>
                            <div class="atext">
                                <b>{a.text.clone()}</b>
                                {(!meta.is_empty()).then(|| view! { <small>{meta}</small> })}
                            </div>
                            <button
                                type="button"
                                class="iconbtn sm"
                                aria-label=move || st.tx("Remove", "நீக்கு")
                                on:click=move |_| {
                                    if util::confirm(&format!("{}\n\n{}", st.tx("Remove this action item?", "இந்தச் செயலை நீக்கவா?"), a2.text)) {
                                        st.put_action(&mid.get_value(), ActionItem { deleted: true, ..a2.clone() });
                                    }
                                }
                            >
                                {icon("x")}
                            </button>
                        </div>
                    }
                })
                .collect_view(),
        )
    };
    let who_options = move || {
        let m = meeting.get_untracked();
        let mut names: Vec<String> = m.as_ref().map(|m| attendees(st, m).iter().map(|x| x.f.name.clone()).collect()).unwrap_or_default();
        names.insert(0, st.organizer());
        names.into_iter().map(|n| view! { <option value=n></option> }).collect_view()
    };

    /* ----- next meeting ----- */
    let next_date = move || meeting.with(|m| m.as_ref().map(|m| m.minutes.next_date.clone()).unwrap_or_default());

    /* ----- summary, share, print ----- */
    let summary = move || {
        let m = meeting.get()?;
        let list = attendees(st, &m);
        let (men, women) = gender_split(&list);
        let members = st.dir.with(|d| d.members(&m.fig).len());
        let lang = st.lang();
        let extra = pick(lang, format!(" · {members} members"), format!(" · உறுப்பினர்கள் {members}"), format!(" · {members} ಸದಸ್ಯರು"));
        Some(view! {
            <p class="msum">
                {present_line(lang, list.len(), men, women)}
                {extra}
            </p>
        })
    };
    let saved_line = move || {
        let m = meeting.get()?;
        let lang = st.lang();
        if m.minutes.at.is_empty() {
            return None;
        }
        let when = fmt_date(lang, &m.minutes.at[..10.min(m.minutes.at.len())]);
        let who = m.minutes.by.clone();
        let state = if m.dirty { st.tx("Saved on this phone · not uploaded yet", "இந்த கைபேசியில் சேமிக்கப்பட்டது · இன்னும் பதிவேறவில்லை") } else { st.tx("Synced", "ஒத்திசைந்தது") };
        Some(view! {
            <p class="muted small">
                {pick(lang, format!("Last edited by {who}, {when} · "), format!("கடைசியாகத் திருத்தியவர் {who}, {when} · "), format!("ಕೊನೆಯದಾಗಿ ತಿದ್ದಿದವರು {who}, {when} · "))}
                {state}
            </p>
        })
    };
    let share = move |_| {
        commit();
        if let Some(m) = meeting.get_untracked() {
            util::share_text(&format!("Minutes – {}", m.fig), &share_text(st, &m));
        }
    };
    let print = move |_| {
        commit();
        util::print();
    };

    view! {
        <header class="mhead">
            <MeetingHead meeting=meeting tab="minutes" />
        </header>
        <main class="wrap narrow minutes">
            {summary}
            <section class="sec stack">
                <div class="fld">
                    <span>{move || st.tx("Topic / agenda", "தலைப்பு / நிகழ்ச்சி நிரல்")}</span>
                    <div class="chips">
                        {TOPICS
                            .iter()
                            .map(|t| {
                                let t = *t;
                                view! {
                                    <button
                                        type="button"
                                        class="chip"
                                        aria-pressed=move || (topic_now() == t).to_string()
                                        on:click=move |_| {
                                            custom.set(String::new());
                                            set_topic(if topic_now() == t { String::new() } else { t.to_string() });
                                        }
                                    >
                                        {move || topic_label(st.lang(), t)}
                                    </button>
                                }
                            })
                            .collect_view()}
                    </div>
                    <input
                        class="inp"
                        autocomplete="off"
                        placeholder=move || st.tx("Or type a topic", "அல்லது தலைப்பை எழுதவும்")
                        prop:value=move || custom.get()
                        on:input=move |ev| custom.set(event_target_value(&ev))
                        on:change=move |ev| set_topic(event_target_value(&ev).trim().to_string())
                    />
                </div>
                <label class="fld">
                    <span>{move || st.tx("What was discussed", "என்ன பேசப்பட்டது")}</span>
                    {text_box(
                        discussion,
                        6,
                        "Main points, questions farmers raised, information shared…",
                        "முக்கியக் கருத்துகள், விவசாயிகள் எழுப்பிய கேள்விகள், பகிர்ந்த தகவல்கள்…",
                    )}
                </label>
                <label class="fld">
                    <span>{move || st.tx("Decisions taken", "எடுத்த முடிவுகள்")}</span>
                    {text_box(decisions, 3, "What the group agreed", "குழு ஒப்புக்கொண்டவை")}
                </label>
            </section>

            <section class="sec">
                <div class="sec-h">
                    <h2>{move || st.tx("Action items", "செய்ய வேண்டியவை")}</h2>
                    <span class="muted">{move || st.tx("Who does what, by when", "யார், என்ன, எப்போதுக்குள்")}</span>
                </div>
                <div class="alist">{actions_list}</div>
                <form class="aadd" on:submit=add_action>
                    <input
                        class="inp"
                        autocomplete="off"
                        placeholder=move || st.tx("Add an action item", "செயலைச் சேர்")
                        aria-label=move || st.tx("Action item", "செயல்")
                        prop:value=move || new_text.get()
                        on:input=move |ev| new_text.set(event_target_value(&ev))
                    />
                    <div class="aadd-row">
                        <input
                            class="inp"
                            list="who-list"
                            autocomplete="off"
                            autocapitalize="words"
                            placeholder=move || st.tx("Who", "யார்")
                            aria-label=move || st.tx("Who", "யார்")
                            prop:value=move || new_who.get()
                            on:input=move |ev| new_who.set(event_target_value(&ev))
                        />
                        <input
                            class="inp"
                            type="date"
                            aria-label=move || st.tx("By when", "எப்போதுக்குள்")
                            prop:value=move || new_due.get()
                            on:input=move |ev| new_due.set(event_target_value(&ev))
                        />
                        <button type="submit" class="btn" disabled=move || new_text.get().trim().is_empty()>
                            {icon("plus")}
                            {move || st.tx("Add", "சேர்")}
                        </button>
                    </div>
                    <datalist id="who-list">{who_options}</datalist>
                </form>
            </section>

            <section class="sec">
                <label class="fld">
                    <span>{move || st.tx("Next meeting", "அடுத்த கூட்டம்")}</span>
                    <input
                        class="inp"
                        type="date"
                        prop:value=next_date
                        on:change=move |ev| {
                            let d = event_target_value(&ev);
                            st.set_minutes_text(&mid.get_value(), |mn| mn.next_date = d);
                        }
                    />
                </label>
            </section>

            <div class="sec meta">
                {saved_line}
                <div class="btnrow">
                    <button type="button" class="btn" on:click=print>
                        {icon("print")}
                        {move || st.tx("Print / PDF", "அச்சிடு / PDF")}
                    </button>
                </div>
            </div>
            {move || meeting.get().map(|m| view! { <PrintSheet m=m /> })}
        </main>
        <footer class="mfoot">
            <div class="wrap narrow mfoot-in">
                <button type="button" class="btn lg" on:click=share>
                    {icon("share")}
                    {move || st.tx("Share", "பகிர்")}
                </button>
                <a class="btn primary lg" href="#/">
                    {move || st.tx("Done", "முடிந்தது")}
                </a>
            </div>
        </footer>
    }
    .into_any()
}

/// Printed minutes with an attendance register (signature column). Hidden on screen.
#[component]
fn PrintSheet(m: Meeting) -> impl IntoView {
    let st = use_st();
    let lang = st.lang();
    let list = attendees(st, &m);
    let (men, women) = gender_split(&list);
    let mn = m.minutes.clone();
    let l = move |en: &'static str, ta: &'static str| tr(lang, en, ta);
    let by = if mn.by.is_empty() { m.created_by.clone() } else { mn.by.clone() };
    let block = move |title: &'static str, body: String| {
        view! {
            <h2>{title}</h2>
            <p class="pre">{if body.trim().is_empty() { "—".to_string() } else { body }}</p>
        }
    };
    let actions: Vec<ActionItem> = mn.live_actions().cloned().collect();
    view! {
        <div class="print-sheet" aria-hidden="true">
            <h1>{l("Minutes of FIG meeting", "FIG கூட்டக் குறிப்பு")}</h1>
            <table class="pmeta">
                <tr>
                    <th>"FPO"</th>
                    <td>{format!("{} · {}", st.fpo_name(), st.fpo_info().map(|f| f.cluster).unwrap_or_default())}</td>
                    <th>{l("Date", "தேதி")}</th>
                    <td>{fmt_date(lang, &m.date)}</td>
                </tr>
                <tr>
                    <th>"FIG"</th>
                    <td>{m.fig.clone()}</td>
                    <th>{l("Topic", "தலைப்பு")}</th>
                    <td>{topic_label(lang, &m.topic)}</td>
                </tr>
                <tr>
                    <th>{l("Attendance", "வருகை")}</th>
                    <td>{present_line(lang, list.len(), men, women)}</td>
                    <th>{l("Recorded by", "பதிவு செய்தவர்")}</th>
                    <td>{by}</td>
                </tr>
            </table>
            {block(l("Discussion", "கலந்துரையாடல்"), mn.discussion.clone())}
            {block(l("Decisions", "முடிவுகள்"), mn.decisions.clone())}
            <h2>{l("Action items", "செய்ய வேண்டியவை")}</h2>
            {if actions.is_empty() {
                view! { <p>"—"</p> }.into_any()
            } else {
                view! {
                    <table class="ptable">
                        <tr>
                            <th>"#"</th>
                            <th>{l("Action", "செயல்")}</th>
                            <th>{l("Who", "யார்")}</th>
                            <th>{l("By when", "எப்போதுக்குள்")}</th>
                            <th>{l("Status", "நிலை")}</th>
                        </tr>
                        {actions
                            .into_iter()
                            .enumerate()
                            .map(|(i, a)| {
                                view! {
                                    <tr>
                                        <td>{i + 1}</td>
                                        <td>{a.text}</td>
                                        <td>{a.who}</td>
                                        <td>{if a.due.is_empty() { String::new() } else { fmt_date(lang, &a.due) }}</td>
                                        <td>{if a.done { l("Done", "முடிந்தது") } else { l("Open", "நிலுவை") }}</td>
                                    </tr>
                                }
                            })
                            .collect_view()}
                    </table>
                }
                    .into_any()
            }}
            <p>
                <b>{l("Next meeting: ", "அடுத்த கூட்டம்: ")}</b>
                {if mn.next_date.is_empty() { "—".to_string() } else { fmt_date(lang, &mn.next_date) }}
            </p>
            <h2>{format!("{} ({})", l("Attendance register", "வருகைப் பதிவேடு"), list.len())}</h2>
            <table class="ptable reg">
                <tr>
                    <th>"#"</th>
                    <th>{l("Folio", "ஃபோலியோ")}</th>
                    <th>{l("Name", "பெயர்")}</th>
                    <th>{l("Father / husband", "தந்தை / கணவர்")}</th>
                    <th>{l("Village", "கிராமம்")}</th>
                    <th>{l("Signature", "கையொப்பம்")}</th>
                </tr>
                {list
                    .iter()
                    .enumerate()
                    .map(|(i, x)| {
                        view! {
                            <tr>
                                <td>{i + 1}</td>
                                <td>{if x.f.pending { String::new() } else { x.f.folio().to_string() }}</td>
                                <td>{x.f.name.clone()}</td>
                                <td>{x.f.father.clone()}</td>
                                <td>{x.f.village.clone()}</td>
                                <td></td>
                            </tr>
                        }
                    })
                    .collect_view()}
            </table>
        </div>
    }
}

/// One row per meeting, English headers so it opens cleanly in Excel.
pub fn minutes_csv(meetings: &[Meeting], st: AppState) -> String {
    let mut out = String::from("\u{feff}meeting_date,fig,topic,present,men,women,discussion,decisions,action_items,next_meeting,recorded_by,recorded_at\r\n");
    let mut ms: Vec<&Meeting> = meetings.iter().filter(|m| !m.deleted).collect();
    ms.sort_by(|a, b| a.date.cmp(&b.date).then(a.fig.cmp(&b.fig)));
    for m in ms {
        let list = attendees(st, m);
        let (men, women) = gender_split(&list);
        let acts = m
            .minutes
            .live_actions()
            .map(|a| {
                let mut s = a.text.clone();
                if !a.who.is_empty() {
                    s.push_str(&format!(" – {}", a.who));
                }
                if !a.due.is_empty() {
                    s.push_str(&format!(" (by {})", a.due));
                }
                if a.done {
                    s.push_str(" [done]");
                }
                s
            })
            .collect::<Vec<_>>()
            .join("; ");
        let row = [
            m.date.clone(),
            m.fig.clone(),
            m.topic.clone(),
            list.len().to_string(),
            men.to_string(),
            women.to_string(),
            m.minutes.discussion.clone(),
            m.minutes.decisions.clone(),
            acts,
            m.minutes.next_date.clone(),
            m.minutes.by.clone(),
            m.minutes.at.clone(),
        ];
        out.push_str(&row.iter().map(|v| csv_cell(v)).collect::<Vec<_>>().join(","));
        out.push_str("\r\n");
    }
    out
}
