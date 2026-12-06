use leptos::prelude::*;
use std::collections::HashSet;

use super::{icon, open_dialog, Topbar};
use crate::i18n::{fmt_date, fmt_short, month, pick, rel_day, topic_label};
use crate::model::{short_fig, ActionItem, Meeting};
use crate::search::norm;
use crate::state::{use_st, Dialog};
use crate::util::{parse_ymd, today};

#[derive(Clone, PartialEq)]
struct Stats {
    meetings: usize,
    month_meetings: usize,
    figs_met: usize,
    total: usize,
    reached: usize,
    farmers: usize,
    new_total: usize,
    new_month: usize,
}

#[derive(Clone, PartialEq)]
struct FigRow {
    fig: String,
    members: usize,
    meetings: usize,
    last: Option<String>,
    rate: Option<f64>,
}

#[derive(Clone, Copy, PartialEq)]
enum Sort {
    Name,
    Meetings,
    Last,
    Rate,
}

const PREVIEW: usize = 10;

fn by_date(a: &Meeting, b: &Meeting) -> std::cmp::Ordering {
    a.date.cmp(&b.date).then_with(|| a.created_at.cmp(&b.created_at))
}

fn nice_max(v: usize) -> usize {
    let step = match v {
        0..=10 => 2,
        11..=20 => 4,
        21..=50 => 10,
        _ => 20,
    };
    (v.div_ceil(step) * step).max(step * 2)
}

#[component]
pub fn Home() -> impl IntoView {
    let st = use_st();
    let live = Memo::new(move |_| st.meetings.with(|ms| ms.iter().filter(|m| !m.deleted).cloned().collect::<Vec<_>>()));

    let stats = Memo::new(move |_| {
        let ms = live.get();
        let today = today();
        let mon = &today[..7];
        Stats {
            meetings: ms.len(),
            month_meetings: ms.iter().filter(|m| m.date.starts_with(mon)).count(),
            figs_met: ms.iter().map(|m| &m.fig).collect::<HashSet<_>>().len(),
            total: ms.iter().map(Meeting::count).sum(),
            reached: ms.iter().flat_map(|m| m.present_ids().cloned()).collect::<HashSet<_>>().len(),
            farmers: st.dir.with(|d| d.all.len()),
            new_total: st.farmers.with(|v| v.len()),
            new_month: st.farmers.with(|v| v.iter().filter(|f| f.joined.as_deref().unwrap_or("").starts_with(mon)).count()),
        }
    });

    let tiles = move || {
        let s = stats.get();
        let reach = if s.farmers > 0 { s.reached as f64 / s.farmers as f64 } else { 0.0 };
        let pct = format!("{}%", (reach * 100.0).round());
        let nfig = st.dir.with(|d| d.figs.len());
        view! {
            <section class="tiles">
                <div class="tile">
                    <span class="tile-label">{st.tx("Meetings held", "நடந்த கூட்டங்கள்")}</span>
                    <span class="tile-value">{s.meetings}</span>
                    <span class="tile-sub">
                        {
                            let (mm, met) = (s.month_meetings, s.figs_met);
                            st.pick(
                                format!("{mm} this month · {met} of {nfig} FIGs met"),
                                format!("இந்த மாதம் {mm} · {nfig}-இல் {met} FIG"),
                                format!("ಈ ತಿಂಗಳು {mm} · {nfig} ರಲ್ಲಿ {met} FIG"),
                            )
                        }
                    </span>
                </div>
                <div class="tile">
                    <span class="tile-label">{st.tx("Attendance marked", "பதிவான வருகை")}</span>
                    <span class="tile-value">{s.total}</span>
                    <span class="tile-sub">
                        {match s.meetings {
                            0 => st.tx("No meetings yet", "இன்னும் கூட்டங்கள் இல்லை").to_string(),
                            n => {
                                let avg = (s.total as f64 / n as f64).round();
                                st.pick(
                                    format!("avg {avg} farmers per meeting"),
                                    format!("ஒரு கூட்டத்திற்குச் சராசரி {avg} பேர்"),
                                    format!("ಪ್ರತಿ ಸಭೆಗೆ ಸರಾಸರಿ {avg} ರೈತರು"),
                                )
                            }
                        }}
                    </span>
                </div>
                <div class="tile">
                    <span class="tile-label">{st.tx("Farmers reached", "சென்றடைந்த விவசாயிகள்")}</span>
                    <span class="tile-value">{s.reached}</span>
                    <div class="meter" role="img" aria-label=pct.clone()>
                        <i style=format!("width:{:.1}%", reach * 100.0)></i>
                    </div>
                    <span class="tile-sub">
                        {
                            let f = s.farmers;
                            st.pick(format!("{pct} of all {f} members"), format!("மொத்த {f} பேரில் {pct}"), format!("ಒಟ್ಟು {f} ಸದಸ್ಯರಲ್ಲಿ {pct}"))
                        }
                    </span>
                </div>
                <div class="tile">
                    <span class="tile-label">{st.tx("New farmers added", "புதிதாகச் சேர்ந்தவர்கள்")}</span>
                    <span class="tile-value">{s.new_total}</span>
                    <span class="tile-sub">
                        {
                            let k = s.new_month;
                            st.pick(format!("{k} this month"), format!("இந்த மாதம் {k}"), format!("ಈ ತಿಂಗಳು {k}"))
                        }
                    </span>
                </div>
            </section>
        }
    };

    let chart = move || {
        let mut ms = live.get();
        let lang = st.lang();
        if ms.is_empty() {
            return view! {
                <div class="empty">
                    <b>{st.tx("No meetings yet", "இன்னும் கூட்டங்கள் இல்லை")}</b>
                    {st.tx("Start a meeting and attendance will show up here.", "கூட்டம் தொடங்கியதும் வருகை இங்கே தெரியும்.")}
                </div>
            }
            .into_any();
        }
        ms.sort_by(by_date);
        let last: Vec<Meeting> = ms.split_off(ms.len().saturating_sub(12));
        let max = nice_max(last.iter().map(Meeting::count).max().unwrap_or(0));
        let n = last.len();
        let dir = st.dir.get();
        let first_label = fmt_short(lang, &last[0].date);
        let last_label = fmt_short(lang, &last[n - 1].date);
        let bars = last
            .iter()
            .enumerate()
            .map(|(i, m)| {
                let v = m.count();
                let members = dir.members(&m.fig).len();
                let edge = if i < 2 { "bar l" } else if i + 2 >= n { "bar r" } else { "bar" };
                let when = format!(
                    "{}{}",
                    fmt_date(lang, &m.date),
                    if m.topic.is_empty() { String::new() } else { format!(" · {}", topic_label(lang, &m.topic)) }
                );
                let what = pick(
                    lang,
                    format!("{v} present · {members} members"),
                    format!("{v} பேர் வருகை · {members} உறுப்பினர்கள்"),
                    format!("{v} ಹಾಜರು · {members} ಸದಸ್ಯರು"),
                );
                let aria = format!("{}, {when}, {what}", m.fig);
                view! {
                    <a class=edge href=format!("#/meeting/{}", m.id) style=format!("--h:{:.1}%", v as f64 / max as f64 * 100.0) aria-label=aria>
                        <span class="bar-fill"></span>
                        {(i == n - 1).then(|| view! { <span class="bar-val">{v}</span> })}
                        <span class="tip" aria-hidden="true">
                            <b>{m.fig.clone()}</b>
                            {when}
                            <br />
                            {what}
                        </span>
                    </a>
                }
            })
            .collect_view();
        view! {
            <div class="chart">
                <div class="chart-y" aria-hidden="true">
                    <span>{max}</span>
                    <span>{max / 2}</span>
                    <span>"0"</span>
                </div>
                <div class="chart-plot">
                    <div class="grid-lines">
                        <i></i>
                        <i></i>
                        <i></i>
                    </div>
                    <div class="bars">{bars}</div>
                </div>
            </div>
            <div class="chart-x">
                <span>{first_label}</span>
                {(n > 1).then(|| view! { <span>{last_label}</span> })}
            </div>
        }
        .into_any()
    };

    let recent = move || {
        let mut ms = live.get();
        let lang = st.lang();
        if ms.is_empty() {
            return view! {
                <div class="empty">
                    <b>{st.tx("Nothing here yet", "இன்னும் எதுவும் இல்லை")}</b>
                    {st.tx("Meetings you record will be listed here.", "நீங்கள் பதியும் கூட்டங்கள் இங்கே வரும்.")}
                </div>
            }
            .into_any();
        }
        ms.sort_by(|a, b| by_date(b, a));
        let dir = st.dir.get();
        view! {
            <div class="mlist">
                {ms
                    .into_iter()
                    .take(6)
                    .map(|m| {
                        let (_, mo, d) = parse_ymd(&m.date).unwrap_or((0, 1, 1));
                        let members = dir.members(&m.fig).len();
                        let topic = if m.topic.is_empty() { st.tx("No topic", "தலைப்பு இல்லை").to_string() } else { topic_label(lang, &m.topic) };
                        view! {
                            <a class="mitem" href=format!("#/meeting/{}", m.id)>
                                <span class="mdate">
                                    <b>{d}</b>
                                    <small>{month(lang, mo)}</small>
                                </span>
                                <span class="mbody">
                                    <b>{m.fig.clone()}</b>
                                    <small>
                                        {topic}
                                        {m.minutes.has_content().then(|| view! { <span class="mom">{st.tx("Minutes", "குறிப்பு")}</span> })}
                                        {m.dirty.then(|| view! { <span class="dot" title="Not synced yet"></span> })}
                                    </small>
                                </span>
                                <span class="mnum">
                                    {m.count()}
                                    <small>{pick(lang, format!("of {members}"), format!("{members}-இல்"), format!("{members} ರಲ್ಲಿ"))}</small>
                                </span>
                            </a>
                        }
                    })
                    .collect_view()}
            </div>
        }
        .into_any()
    };

    // follow-ups agreed at meetings that are not done yet
    let actions = Memo::new(move |_| {
        let mut v: Vec<(ActionItem, Meeting)> = live
            .get()
            .into_iter()
            .flat_map(|m| m.minutes.live_actions().filter(|a| !a.done).cloned().map(|a| (a, m.clone())).collect::<Vec<_>>())
            .collect();
        // overdue and soonest first; no due date last
        v.sort_by(|a, b| (a.0.due.is_empty(), &a.0.due, &a.1.date).cmp(&(b.0.due.is_empty(), &b.0.due, &b.1.date)));
        v
    });
    let action_card = move || {
        let v = actions.get();
        if v.is_empty() {
            return None;
        }
        let lang = st.lang();
        let n = v.len();
        let today = today();
        Some(view! {
            <section class="card">
                <div class="card-h">
                    <div>
                        <h2>{move || st.tx("Open action items", "நிலுவையில் உள்ள செயல்கள்")}</h2>
                        <p class="muted">{move || st.tx("Agreed in meeting minutes", "கூட்டக் குறிப்புகளில் முடிவானவை")}</p>
                    </div>
                    <span class="muted">{n}</span>
                </div>
                <div class="alist">
                    {v
                        .into_iter()
                        .take(8)
                        .map(|(a, m)| {
                            let overdue = !a.due.is_empty() && a.due < today;
                            let mid = m.id.clone();
                            let a2 = a.clone();
                            let meta = [
                                (!a.who.is_empty()).then(|| a.who.clone()),
                                Some(short_fig(&m.fig).to_string()),
                                (!a.due.is_empty())
                                    .then(|| {
                                        let d = fmt_short(lang, &a.due);
                                        pick(lang, format!("due {d}"), format!("{d} வரை"), format!("{d} ರೊಳಗೆ"))
                                    }),
                            ]
                            .into_iter()
                            .flatten()
                            .collect::<Vec<_>>()
                            .join(" · ");
                            view! {
                                <div class="aitem" class:late=overdue>
                                    <button
                                        type="button"
                                        class="acheck"
                                        aria-label=move || st.tx("Mark done", "முடிந்தது எனக் குறி")
                                        on:click=move |_| {
                                            st.put_action(&mid, ActionItem { done: true, ..a2.clone() });
                                            st.notify(st.tx("Marked done", "முடிந்தது").to_string(), None);
                                        }
                                    ></button>
                                    <a href=format!("#/meeting/{}/minutes", m.id)>
                                        <b>{a.text.clone()}</b>
                                        <small>{meta}</small>
                                    </a>
                                </div>
                            }
                        })
                        .collect_view()}
                </div>
            </section>
        })
    };

    // FIG coverage table
    let sort = RwSignal::new(Sort::Last);
    let filter = RwSignal::new(String::new());
    let show_all = RwSignal::new(false);
    let rows = Memo::new(move |_| {
        let ms = live.get();
        let dir = st.dir.get();
        dir.figs
            .iter()
            .map(|g| {
                let mem = dir.members(g);
                let mine: Vec<&Meeting> = ms.iter().filter(|m| &m.fig == g).collect();
                let rates: Vec<f64> = mine
                    .iter()
                    .map(|m| if mem.is_empty() { 0.0 } else { mem.iter().filter(|x| m.is_present(&x.f.id)).count() as f64 / mem.len() as f64 })
                    .collect();
                FigRow {
                    fig: g.clone(),
                    members: mem.len(),
                    meetings: mine.len(),
                    last: mine.iter().map(|m| m.date.clone()).max(),
                    rate: (!rates.is_empty()).then(|| rates.iter().sum::<f64>() / rates.len() as f64),
                }
            })
            .collect::<Vec<_>>()
    });
    let table = move || {
        let q = norm(&filter.get());
        let lang = st.lang();
        let mut list: Vec<FigRow> = rows.get().into_iter().filter(|r| q.is_empty() || norm(&r.fig).contains(&q)).collect();
        match sort.get() {
            Sort::Name => list.sort_by(|a, b| a.fig.cmp(&b.fig)),
            Sort::Meetings => list.sort_by(|a, b| b.meetings.cmp(&a.meetings).then(a.fig.cmp(&b.fig))),
            Sort::Last => list.sort_by(|a, b| a.last.cmp(&b.last).then(a.fig.cmp(&b.fig))),
            Sort::Rate => list.sort_by(|a, b| b.rate.unwrap_or(-1.0).total_cmp(&a.rate.unwrap_or(-1.0)).then(a.fig.cmp(&b.fig))),
        }
        if q.is_empty() && !show_all.get() {
            list.truncate(PREVIEW);
        }
        if list.is_empty() {
            return view! {
                <tr>
                    <td colspan="6">
                        <div class="empty">
                            <b>{st.tx("No FIG matches", "பொருந்தும் FIG இல்லை")}</b>
                        </div>
                    </td>
                </tr>
            }
            .into_any();
        }
        list.into_iter()
            .map(|r| {
                let g = r.fig.clone();
                view! {
                    <tr>
                        <td class="fig-name">{short_fig(&r.fig).to_string()}</td>
                        <td class="r num hide-sm">{r.members}</td>
                        <td class="r num">{r.meetings}</td>
                        <td>
                            {match &r.last {
                                Some(d) => view! { <span title=fmt_date(lang, d)>{rel_day(lang, d)}</span> }.into_any(),
                                None => view! { <span class="pill warn">{st.tx("Not met yet", "சந்திக்கவில்லை")}</span> }.into_any(),
                            }}
                        </td>
                        <td class="hide-sm">
                            {match r.rate {
                                None => view! { <span class="muted">"—"</span> }.into_any(),
                                Some(rate) => {
                                    view! {
                                        <div class="rate">
                                            <div class="meter">
                                                <i style=format!("width:{:.1}%", (rate * 100.0).min(100.0))></i>
                                            </div>
                                            <span>{format!("{}%", (rate * 100.0).round())}</span>
                                        </div>
                                    }
                                        .into_any()
                                }
                            }}
                        </td>
                        <td class="r">
                            <button type="button" class="btn sm ghost" on:click=move |_| open_dialog(st, Dialog::NewMeeting(Some(g.clone())))>
                                {st.tx("Start", "தொடங்கு")}
                            </button>
                        </td>
                    </tr>
                }
            })
            .collect_view()
            .into_any()
    };
    let sort_btn = move |key: Sort, en: &'static str, ta: &'static str| {
        view! {
            <button type="button" class="sortbtn" aria-sort=move || (sort.get() == key).then_some("ascending") on:click=move |_| sort.set(key)>
                {move || st.tx(en, ta)}
            </button>
        }
    };

    view! {
        <Topbar active="home" />
        <main class="wrap">
            <section class="hero">
                <div>
                    <h1>
                        {move || format!("{} FPO", st.fpo_name())}
                        <Show when=move || !st.locked()>
                            <button type="button" class="linkbtn" on:click=move |_| st.picking_fpo.set(true)>
                                {move || st.tx("Change", "மாற்று")}
                            </button>
                        </Show>
                    </h1>
                    <p class="lede">
                        {move || {
                            let n = st.dir.with(|d| d.all.len());
                            let g = st.dir.with(|d| d.figs.len());
                            st.pick(
                                format!("FIG meetings · {g} FIGs · {n} farmers"),
                                format!("FIG கூட்டங்கள் · {g} FIG-கள் · {n} விவசாயிகள்"),
                                format!("FIG ಸಭೆಗಳು · {g} FIG · {n} ರೈತರು"),
                            )
                        }}
                    </p>
                </div>
                <button type="button" class="btn primary lg" on:click=move |_| open_dialog(st, Dialog::NewMeeting(None))>
                    {icon("plus")}
                    {move || st.tx("Start a meeting", "கூட்டத்தைத் தொடங்கு")}
                </button>
            </section>
            {tiles}
            {action_card}
            <section class="grid2">
                <div class="card">
                    <div class="card-h">
                        <h2>{move || st.tx("Attendance by meeting", "கூட்ட வாரியான வருகை")}</h2>
                        <span class="muted">{move || st.tx("Farmers present, last 12 meetings", "கடைசி 12 கூட்டங்களின் வருகை")}</span>
                    </div>
                    {chart}
                </div>
                <div class="card">
                    <div class="card-h">
                        <h2>{move || st.tx("Recent meetings", "சமீபத்திய கூட்டங்கள்")}</h2>
                        {move || {
                            let n = live.with(|m| m.len());
                            (n > 6).then(|| view! { <span class="muted">{st.pick(format!("{n} total"), format!("மொத்தம் {n}"), format!("ಒಟ್ಟು {n}"))}</span> })
                        }}
                    </div>
                    {recent}
                </div>
            </section>
            <section class="card">
                <div class="card-h">
                    <div>
                        <h2>{move || st.tx("FIG coverage", "FIG வாரியான நிலை")}</h2>
                        <p class="muted">
                            {move || st.tx(
                                "Groups not met for longest come first",
                                "நீண்ட நாட்களாகச் சந்திக்காத குழுக்கள் முதலில்",
                            )}
                        </p>
                    </div>
                    <label class="search sm">
                        {icon("search")}
                        <input
                            type="search"
                            placeholder=move || st.tx("Filter FIGs", "FIG தேடு")
                            aria-label=move || st.tx("Filter FIGs", "FIG தேடு")
                            prop:value=move || filter.get()
                            on:input=move |ev| filter.set(event_target_value(&ev))
                        />
                    </label>
                </div>
                <div class="tbl-wrap">
                    <table>
                        <thead>
                            <tr>
                                <th>{sort_btn(Sort::Name, "FIG", "FIG")}</th>
                                <th class="r hide-sm">{move || st.tx("Members", "உறுப்பினர்")}</th>
                                <th class="r">{sort_btn(Sort::Meetings, "Meetings", "கூட்டங்கள்")}</th>
                                <th>{sort_btn(Sort::Last, "Last met", "கடைசிச் சந்திப்பு")}</th>
                                <th class="hide-sm">{sort_btn(Sort::Rate, "Avg. turnout", "சராசரி வருகை")}</th>
                                <th>
                                    <span class="sr">"Action"</span>
                                </th>
                            </tr>
                        </thead>
                        <tbody>{table}</tbody>
                    </table>
                </div>
                {move || {
                    filter.with(|f| f.trim().is_empty()).then(|| {
                        let n = st.dir.with_untracked(|d| d.figs.len());
                        view! {
                            <div class="tbl-more">
                                <button type="button" class="btn sm ghost" on:click=move |_| show_all.update(|v| *v = !*v)>
                                    {move || {
                                        if show_all.get() {
                                            st.pick("Show fewer".to_string(), "குறைவாகக் காட்டு".to_string(), "ಕಡಿಮೆ ತೋರಿಸಿ".to_string())
                                        } else {
                                            st.pick(format!("Show all {n} FIGs"), format!("அனைத்து {n} FIG-களையும் காட்டு"), format!("ಎಲ್ಲಾ {n} FIG ತೋರಿಸಿ"))
                                        }
                                    }}
                                </button>
                            </div>
                        }
                    })
                }}
            </section>
        </main>
    }
}
