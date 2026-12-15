//! Master view screens: all FPOs, one FPO, one meeting. Everything here only displays data.
use leptos::prelude::*;
use std::collections::{BTreeMap, HashSet};

use super::{use_master, FpoMeeting, Master};
use crate::i18n::{fmt_date, month, rel_day, Lang};
use crate::model::{nat_cmp, FpoInfo, Meeting};
use crate::util::{self, csv_cell, days_ago, download, parse_ymd, today};
use crate::views::icon;

const PERIODS: [(i64, &str); 4] = [(30, "Last 30 days"), (90, "Last 90 days"), (365, "Last 12 months"), (0, "All time")];

fn in_period(m: &Meeting, days: i64) -> bool {
    days == 0 || days_ago(&m.date) < days
}

fn period_label(days: i64) -> &'static str {
    PERIODS.iter().find(|p| p.0 == days).map(|p| p.1).unwrap_or("All time")
}

fn open_actions(m: &Meeting) -> usize {
    m.minutes.live_actions().filter(|a| !a.done).count()
}

#[derive(Clone, Debug, Default, PartialEq)]
struct Stats {
    meetings: usize,
    /// Attendance marks (one per farmer per meeting).
    attendances: usize,
    /// Different farmers present at least once.
    reached: usize,
    figs_met: usize,
}

fn stats<'a>(ms: impl Iterator<Item = &'a Meeting>) -> Stats {
    let (mut s, mut people, mut figs) = (Stats::default(), HashSet::new(), HashSet::new());
    for m in ms {
        s.meetings += 1;
        s.attendances += m.count();
        people.extend(m.present_ids().cloned());
        figs.insert(m.fig.clone());
    }
    s.reached = people.len();
    s.figs_met = figs.len();
    s
}

fn pct(n: usize, of: u32) -> f64 {
    if of == 0 {
        0.0
    } else {
        (n as f64 / of as f64 * 100.0).min(100.0)
    }
}

#[derive(Clone, Debug, PartialEq)]
struct Row {
    info: FpoInfo,
    s: Stats,
    last: Option<String>,
    open: usize,
}

/// Period and cluster filters, in one row above the figures.
#[component]
fn Filters(#[prop(default = true)] clusters: bool) -> impl IntoView {
    let me = use_master();
    let cluster_list = move || {
        let mut v: Vec<String> = me.data.with(|d| d.as_ref().map(|s| s.fpos.iter().map(|f| f.cluster.clone()).collect()).unwrap_or_default());
        v.dedup();
        v
    };
    view! {
        <div class="filters">
            <div class="chips" role="group" aria-label="Period">
                {PERIODS
                    .iter()
                    .map(|&(d, label)| {
                        view! {
                            <button type="button" class="chip" aria-pressed=move || (me.period.get() == d).to_string() on:click=move |_| me.period.set(d)>
                                {label}
                            </button>
                        }
                    })
                    .collect_view()}
            </div>
            {clusters
                .then(|| {
                    view! {
                        <div class="chips" role="group" aria-label="Cluster">
                            <button type="button" class="chip" aria-pressed=move || me.cluster.with(String::is_empty).to_string() on:click=move |_| me.cluster.set(String::new())>
                                "All clusters"
                            </button>
                            {move || {
                                cluster_list()
                                    .into_iter()
                                    .map(|c| {
                                        let (c1, c2, c3) = (c.clone(), c.clone(), c);
                                        view! {
                                            <button type="button" class="chip" aria-pressed=move || (me.cluster.get() == c1).to_string() on:click=move |_| me.cluster.set(c2.clone())>
                                                {c3}
                                            </button>
                                        }
                                    })
                                    .collect_view()
                            }}
                        </div>
                    }
                })}
        </div>
    }
}

#[component]
fn Tile(label: &'static str, #[prop(into)] value: Signal<String>, #[prop(into)] sub: Signal<String>, #[prop(optional, into)] meter: Option<Signal<f64>>) -> impl IntoView {
    view! {
        <div class="tile">
            <span class="tile-label">{label}</span>
            <span class="tile-value">{value}</span>
            {meter.map(|m| view! { <div class="meter" role="img" aria-label=move || format!("{:.0}%", m.get())><i style=move || format!("width:{:.1}%", m.get())></i></div> })}
            <span class="tile-sub">{sub}</span>
        </div>
    }
}

fn meeting_item(me: Master, x: &FpoMeeting, show_fpo: bool) -> impl IntoView {
    let (d, mo) = parse_ymd(&x.m.date).map(|(_, m, d)| (d, m)).unwrap_or((0, 1));
    let title = if show_fpo { format!("{} · {}", x.m.fig, me.fpo_name(&x.fpo)) } else { x.m.fig.clone() };
    let mut sub = vec![];
    if !x.m.topic.is_empty() {
        sub.push(x.m.topic.clone());
    }
    if !x.m.created_by.is_empty() {
        sub.push(format!("by {}", x.m.created_by));
    }
    let has_minutes = x.m.minutes.has_content();
    view! {
        <a class="mitem" href=format!("#/fpo/{}/m/{}", x.fpo, x.m.id)>
            <span class="mdate">
                <b>{d}</b>
                <small>{month(Lang::En, mo)}</small>
            </span>
            <span class="mbody">
                <b>{title}</b>
                <small>
                    {sub.join(" · ")}
                    {has_minutes.then(|| view! { <span class="mom">"Minutes"</span> })}
                </small>
            </span>
            <span class="mnum">
                {x.m.count()}
                <small>"present"</small>
            </span>
        </a>
    }
}

fn export_csv(me: Master, ms: &[&FpoMeeting]) {
    let fpos: BTreeMap<String, (String, String)> =
        me.data.with_untracked(|d| d.as_ref().map(|s| s.fpos.iter().map(|f| (f.id.clone(), (f.cluster.clone(), f.name.clone()))).collect()).unwrap_or_default());
    let mut out = String::from("\u{feff}cluster,fpo,date,fig,topic,present,recorded_by,discussion,decisions,next_meeting,action_items,open_action_items\r\n");
    for x in ms {
        let (cluster, name) = fpos.get(&x.fpo).cloned().unwrap_or_default();
        let actions: Vec<String> = x
            .m
            .minutes
            .live_actions()
            .map(|a| {
                let mut s = a.text.clone();
                if !a.who.is_empty() {
                    s.push_str(&format!(" ({})", a.who));
                }
                if !a.due.is_empty() {
                    s.push_str(&format!(" by {}", a.due));
                }
                if a.done {
                    s.push_str(" [done]");
                }
                s
            })
            .collect();
        let row = [
            cluster,
            name,
            x.m.date.clone(),
            x.m.fig.clone(),
            x.m.topic.clone(),
            x.m.count().to_string(),
            x.m.created_by.clone(),
            x.m.minutes.discussion.clone(),
            x.m.minutes.decisions.clone(),
            x.m.minutes.next_date.clone(),
            actions.join("; "),
            open_actions(&x.m).to_string(),
        ];
        out.push_str(&row.iter().map(|v| csv_cell(v)).collect::<Vec<_>>().join(","));
        out.push_str("\r\n");
    }
    download(&format!("all-fpos-meetings-{}.csv", today()), &out, "text/csv;charset=utf-8");
}

/// All FPOs at a glance.
#[component]
pub fn Overview() -> impl IntoView {
    let me = use_master();
    let rows = Memo::new(move |_| {
        let Some(snap) = me.data.get() else { return vec![] };
        let (p, c) = (me.period.get(), me.cluster.get());
        snap.fpos
            .iter()
            .filter(|f| c.is_empty() || f.cluster == c)
            .map(|f| {
                let ms: Vec<&Meeting> = snap.meetings.iter().filter(|x| x.fpo == f.id).map(|x| &x.m).collect();
                Row {
                    info: f.clone(),
                    s: stats(ms.iter().copied().filter(|m| in_period(m, p))),
                    last: ms.first().map(|m| m.date.clone()),
                    open: ms.iter().map(|m| open_actions(m)).sum(),
                }
            })
            .collect::<Vec<_>>()
    });
    let total = Memo::new(move |_| {
        rows.with(|r| {
            let mut t = Stats::default();
            let (mut active, mut open) = (0, 0);
            for x in r {
                t.meetings += x.s.meetings;
                t.attendances += x.s.attendances;
                t.reached += x.s.reached;
                active += usize::from(x.s.meetings > 0);
                open += x.open;
            }
            (t, active, r.len(), open)
        })
    });
    let filtered = move || {
        let snap = me.data.get()?;
        let (p, c) = (me.period.get(), me.cluster.get());
        let ids: HashSet<String> = snap.fpos.iter().filter(|f| c.is_empty() || f.cluster == c).map(|f| f.id.clone()).collect();
        Some((snap, p, ids))
    };
    let recent = move || {
        let (snap, p, ids) = filtered()?;
        let items: Vec<_> = snap.meetings.iter().filter(|x| ids.contains(&x.fpo) && in_period(&x.m, p)).take(20).map(|x| meeting_item(me, x, true)).collect();
        Some(if items.is_empty() {
            view! { <div class="empty"><b>"No meetings in this period"</b>"Try a longer period."</div> }.into_any()
        } else {
            view! { <div class="mlist card">{items}</div> }.into_any()
        })
    };
    let export = move |_| {
        if let Some((snap, p, ids)) = filtered() {
            let ms: Vec<&FpoMeeting> = snap.meetings.iter().filter(|x| ids.contains(&x.fpo) && in_period(&x.m, p)).collect();
            export_csv(me, &ms);
        }
    };

    view! {
        <section class="hero compact">
            <div>
                <h1>"All FPOs"</h1>
                <p class="lede">
                    {move || {
                        let (_, _, n, _) = total.get();
                        let farmers: u32 = rows.with(|r| r.iter().map(|x| x.info.farmers).sum());
                        format!("{n} FPOs · {} farmers · FIG meetings, attendance and minutes", group(farmers as usize))
                    }}
                </p>
            </div>
        </section>
        <Filters />
        <section class="tiles">
            <Tile
                label="Meetings"
                value=Signal::derive(move || group(total.get().0.meetings))
                sub=Signal::derive(move || period_label(me.period.get()).to_lowercase())
            />
            <Tile
                label="Farmers reached"
                value=Signal::derive(move || group(total.get().0.reached))
                sub=Signal::derive(move || format!("{} attendances marked", group(total.get().0.attendances)))
            />
            <Tile
                label="Active FPOs"
                value=Signal::derive(move || {
                    let (_, a, n, _) = total.get();
                    format!("{a} of {n}")
                })
                sub=Signal::derive(|| "held at least one meeting".to_string())
                meter=Signal::derive(move || {
                    let (_, a, n, _) = total.get();
                    pct(a, n as u32)
                })
            />
            <Tile
                label="Open action items"
                value=Signal::derive(move || group(total.get().3))
                sub=Signal::derive(|| "from all meetings so far".to_string())
            />
        </section>

        <section class="sec">
            <div class="sec-h">
                <h2>"FPOs"</h2>
            </div>
            <div class="card">
                <div class="tbl-wrap">
                    <table class="fpotbl">
                        <thead>
                            <tr>
                                <th>"FPO"</th>
                                <th class="r">"Meetings"</th>
                                <th class="r wide">"Farmers reached"</th>
                                <th>"FIGs met"</th>
                                <th>"Last meeting"</th>
                                <th class="r wide">"Open actions"</th>
                            </tr>
                        </thead>
                        <tbody>
                            {move || {
                                let mut prev = String::new();
                                rows.get()
                                    .into_iter()
                                    .map(|r| {
                                        let head = (r.info.cluster != prev).then(|| {
                                            prev = r.info.cluster.clone();
                                            view! { <tr class="grp"><th colspan="6">{r.info.cluster.clone()}</th></tr> }
                                        });
                                        let href = format!("#/fpo/{}", r.info.id);
                                        let href2 = href.clone();
                                        let figs = r.info.figs;
                                        let met = r.s.figs_met;
                                        view! {
                                            {head}
                                            <tr class="click" class:idle=r.s.meetings == 0 on:click=move |_| util::set_hash(&href2)>
                                                <td>
                                                    <a href=href>
                                                        <b>{r.info.name.clone()}</b>
                                                    </a>
                                                    <small class="sub">{format!("{} farmers", group(r.info.farmers as usize))}</small>
                                                </td>
                                                <td class="r num">{r.s.meetings}</td>
                                                <td class="r num wide">{group(r.s.reached)}</td>
                                                <td class="figcell">
                                                    <span class="num">{format!("{met} of {figs}")}</span>
                                                    <div class="meter thin" role="img" aria-label=format!("{met} of {figs} FIGs met")>
                                                        <i style=format!("width:{:.1}%", pct(met, figs))></i>
                                                    </div>
                                                </td>
                                                <td class="when">
                                                    {match &r.last {
                                                        Some(d) => view! { <span>{fmt_date(Lang::En, d)}<small class="sub">{rel_day(Lang::En, d)}</small></span> }.into_any(),
                                                        None => view! { <span class="muted">"None yet"</span> }.into_any(),
                                                    }}
                                                </td>
                                                <td class="r num wide">{r.open}</td>
                                            </tr>
                                        }
                                    })
                                    .collect_view()
                            }}
                        </tbody>
                    </table>
                </div>
            </div>
        </section>

        <section class="sec">
            <div class="sec-h">
                <h2>"Recent meetings"</h2>
                <button type="button" class="btn sm" on:click=export>
                    {icon("download")}
                    "Meetings (CSV)"
                </button>
            </div>
            {recent}
        </section>
    }
}

/// One FPO: its meetings, the FIGs not met yet, open action items.
#[component]
pub fn FpoView(fpo: String) -> impl IntoView {
    let me = use_master();
    me.want_members(&fpo);
    let info = me.data.with_untracked(|d| d.as_ref().and_then(|s| s.fpos.iter().find(|f| f.id == fpo).cloned()));
    let Some(info) = info else {
        return view! { <div class="empty"><b>"FPO not found"</b><a href="#/">"Back to all FPOs"</a></div> }.into_any();
    };
    let id = fpo.clone();
    let mine = move || me.data.get().map(|s| s.meetings.iter().filter(|x| x.fpo == id).cloned().collect::<Vec<_>>()).unwrap_or_default();
    let mine = Memo::new(move |_| mine());
    let st = Memo::new(move |_| {
        let p = me.period.get();
        mine.with(|v| stats(v.iter().map(|x| &x.m).filter(|m| in_period(m, p))))
    });
    let (farmers, figs) = (info.farmers, info.figs);
    let id2 = fpo.clone();
    let not_met = move || {
        let p = me.period.get();
        let members = me.members.with(|m| m.get(&id2).cloned());
        let Some(members) = members else {
            return view! { <div class="loading"><span class="spinner"></span><span>"Loading the member list…"</span></div> }.into_any();
        };
        let met: HashSet<String> = mine.with(|v| v.iter().filter(|x| in_period(&x.m, p)).map(|x| x.m.fig.clone()).collect());
        let mut sizes: BTreeMap<String, usize> = BTreeMap::new();
        for f in members.iter().filter(|f| !f.fig.is_empty()) {
            *sizes.entry(f.fig.clone()).or_default() += 1;
        }
        let mut left: Vec<(String, usize)> = sizes.into_iter().filter(|(g, _)| !met.contains(g)).collect();
        left.sort_by(|a, b| nat_cmp(&a.0, &b.0));
        if left.is_empty() {
            return view! { <p class="okline">"Every FIG has met in this period."</p> }.into_any();
        }
        view! {
            <div class="figchips">
                {left.into_iter().map(|(g, n)| view! { <span class="figchip">{g}<small>{n}</small></span> }).collect_view()}
            </div>
        }
            .into_any()
    };
    let meetings = move || {
        let p = me.period.get();
        let items: Vec<_> = mine.with(|v| v.iter().filter(|x| in_period(&x.m, p)).map(|x| meeting_item(me, x, false)).collect());
        if items.is_empty() {
            view! { <div class="empty"><b>"No meetings in this period"</b>"Try a longer period."</div> }.into_any()
        } else {
            view! { <div class="mlist card">{items}</div> }.into_any()
        }
    };
    let actions = move || {
        let mut v: Vec<(String, String, String, crate::model::ActionItem)> = mine.with(|ms| {
            ms.iter().flat_map(|x| x.m.minutes.live_actions().filter(|a| !a.done).map(|a| (x.m.id.clone(), x.m.fig.clone(), x.m.date.clone(), a.clone())).collect::<Vec<_>>()).collect()
        });
        v.sort_by(|a, b| (a.3.due.is_empty(), &a.3.due).cmp(&(b.3.due.is_empty(), &b.3.due)));
        if v.is_empty() {
            return view! { <p class="muted">"No open action items."</p> }.into_any();
        }
        let fpo = fpo.clone();
        view! {
            <div class="alist">
                {v
                    .into_iter()
                    .map(|(mid, fig, date, a)| {
                        let late = !a.due.is_empty() && a.due < today();
                        let mut sub = vec![format!("{fig} · {}", fmt_date(Lang::En, &date))];
                        if !a.who.is_empty() {
                            sub.push(a.who.clone());
                        }
                        if !a.due.is_empty() {
                            sub.push(format!("due {}", fmt_date(Lang::En, &a.due)));
                        }
                        view! {
                            <div class="aitem" class:late=late>
                                <a href=format!("#/fpo/{}/m/{}", fpo, mid)>
                                    <b>{a.text.clone()}</b>
                                    <small>{sub.join(" · ")}</small>
                                </a>
                            </div>
                        }
                    })
                    .collect_view()}
            </div>
        }
            .into_any()
    };

    view! {
        <a class="back" href="#/">{icon("back")}"All FPOs"</a>
        <section class="hero compact">
            <div>
                <h1>{format!("{} FPO", info.name)}</h1>
                <p class="lede">{format!("{} · {} farmers · {} FIGs · {} villages", info.cluster, group(farmers as usize), figs, info.villages)}</p>
            </div>
        </section>
        <Filters clusters=false />
        <section class="tiles">
            <Tile label="Meetings" value=Signal::derive(move || st.get().meetings.to_string()) sub=Signal::derive(move || period_label(me.period.get()).to_lowercase()) />
            <Tile
                label="Farmers reached"
                value=Signal::derive(move || group(st.get().reached))
                sub=Signal::derive(move || format!("of {} members · {} attendances", group(farmers as usize), group(st.get().attendances)))
                meter=Signal::derive(move || pct(st.get().reached, farmers))
            />
            <Tile
                label="FIGs met"
                value=Signal::derive(move || format!("{} of {figs}", st.get().figs_met))
                sub=Signal::derive(|| "held at least one meeting".to_string())
                meter=Signal::derive(move || pct(st.get().figs_met, figs))
            />
            <Tile
                label="Open action items"
                value=Signal::derive(move || mine.with(|v| v.iter().map(|x| open_actions(&x.m)).sum::<usize>()).to_string())
                sub=Signal::derive(|| "from all meetings so far".to_string())
            />
        </section>
        <section class="sec">
            <div class="sec-h"><h2>"Meetings"</h2></div>
            {meetings}
        </section>
        <section class="sec">
            <div class="sec-h"><h2>"FIGs not met in this period"</h2></div>
            <div class="card">{not_met}</div>
        </section>
        <section class="sec">
            <div class="sec-h"><h2>"Open action items"</h2></div>
            {actions}
        </section>
    }
        .into_any()
}

/// One meeting, read only: who was present, and the minutes.
#[component]
pub fn MeetingView(fpo: String, id: String) -> impl IntoView {
    let me = use_master();
    me.want_members(&fpo);
    let found = me.data.with_untracked(|d| d.as_ref().and_then(|s| s.meetings.iter().find(|x| x.fpo == fpo && x.m.id == id).cloned()));
    let back = format!("#/fpo/{fpo}");
    let Some(x) = found else {
        return view! { <div class="empty"><b>"Meeting not found"</b><a href=back>"Back"</a></div> }.into_any();
    };
    let m = x.m.clone();
    let fpo_name = me.fpo_name(&fpo);
    let mut sub = vec![fmt_date(Lang::En, &m.date)];
    if !m.topic.is_empty() {
        sub.push(m.topic.clone());
    }
    if !m.created_by.is_empty() {
        sub.push(format!("recorded by {}", m.created_by));
    }
    let present: Vec<String> = m.present_ids().cloned().collect();
    let (fpo2, fig) = (fpo.clone(), m.fig.clone());
    let people = move || {
        let members = me.members.with(|mm| mm.get(&fpo2).cloned());
        let Some(members) = members else {
            return view! { <div class="loading"><span class="spinner"></span><span>"Loading names…"</span></div> }.into_any();
        };
        let by_id: BTreeMap<&str, &crate::model::Farmer> = members.iter().map(|f| (f.id.as_str(), f)).collect();
        let mut rows: Vec<(String, String, String, String)> = present
            .iter()
            .map(|fid| match by_id.get(fid.as_str()) {
                Some(f) => (f.name.clone(), f.folio().to_string(), f.village.clone(), if f.fig == fig { String::new() } else { f.fig.clone() }),
                None => (format!("Farmer {fid}"), fid.clone(), String::new(), String::new()),
            })
            .collect();
        rows.sort();
        let here: HashSet<&str> = present.iter().map(String::as_str).collect();
        let mut absent: Vec<(String, String)> = members.iter().filter(|f| f.fig == fig && !here.contains(f.id.as_str())).map(|f| (f.name.clone(), f.village.clone())).collect();
        absent.sort();
        let n_absent = absent.len();
        view! {
            <div class="tbl-wrap">
                <table>
                    <thead>
                        <tr>
                            <th>"Folio"</th>
                            <th>"Name"</th>
                            <th>"Village"</th>
                        </tr>
                    </thead>
                    <tbody>
                        {rows
                            .into_iter()
                            .map(|(name, folio, village, other)| {
                                view! {
                                    <tr>
                                        <td class="num">{folio}</td>
                                        <td>
                                            {name}
                                            {(!other.is_empty()).then(|| view! { <small class="sub">{format!("from {other}")}</small> })}
                                        </td>
                                        <td>{village}</td>
                                    </tr>
                                }
                            })
                            .collect_view()}
                    </tbody>
                </table>
            </div>
            {(n_absent > 0)
                .then(|| {
                    view! {
                        <details class="adv">
                            <summary>{format!("FIG members not present ({n_absent})")}</summary>
                            <ul class="plain">
                                {absent.into_iter().map(|(n, v)| view! { <li>{n}<small class="sub">{v}</small></li> }).collect_view()}
                            </ul>
                        </details>
                    }
                })}
        }
            .into_any()
    };
    let mi = m.minutes.clone();
    let actions: Vec<_> = mi.live_actions().cloned().collect();
    let has_minutes = mi.has_content() || !actions.is_empty();

    view! {
        <a class="back" href=back.clone()>{icon("back")}{format!("{fpo_name} FPO")}</a>
        <section class="mhead-ro card">
            <div class="mtitle">
                <h1>{m.fig.clone()}</h1>
                <p>{sub.join(" · ")}</p>
            </div>
            <div class="mcount">
                <b>{m.count()}</b>
                <small>"present"</small>
            </div>
        </section>
        <section class="sec">
            <div class="sec-h"><h2>"Minutes"</h2></div>
            <div class="card stack">
                {if has_minutes {
                    view! {
                        {(!mi.discussion.is_empty()).then(|| view! { <div class="kv"><span>"Discussed"</span><p class="pre">{mi.discussion.clone()}</p></div> })}
                        {(!mi.decisions.is_empty()).then(|| view! { <div class="kv"><span>"Decisions"</span><p class="pre">{mi.decisions.clone()}</p></div> })}
                        {(!mi.next_date.is_empty()).then(|| view! { <div class="kv"><span>"Next meeting"</span><p>{fmt_date(Lang::En, &mi.next_date)}</p></div> })}
                        {(!actions.is_empty())
                            .then(|| {
                                view! {
                                    <div class="kv">
                                        <span>"Action items"</span>
                                        <ul class="plain">
                                            {actions
                                                .into_iter()
                                                .map(|a| {
                                                    let mut s = vec![];
                                                    if !a.who.is_empty() {
                                                        s.push(a.who.clone());
                                                    }
                                                    if !a.due.is_empty() {
                                                        s.push(format!("due {}", fmt_date(Lang::En, &a.due)));
                                                    }
                                                    view! {
                                                        <li class:done=a.done>
                                                            {if a.done { "✓ " } else { "○ " }}
                                                            {a.text.clone()}
                                                            {(!s.is_empty()).then(|| view! { <small class="sub">{s.join(" · ")}</small> })}
                                                        </li>
                                                    }
                                                })
                                                .collect_view()}
                                        </ul>
                                    </div>
                                }
                            })}
                    }
                        .into_any()
                } else {
                    view! { <p class="muted">"No minutes were written for this meeting."</p> }.into_any()
                }}
            </div>
        </section>
        <section class="sec">
            <div class="sec-h"><h2>{format!("Present ({})", m.count())}</h2></div>
            <div class="card">{people}</div>
        </section>
    }
        .into_any()
}

/// 12,345
fn group(n: usize) -> String {
    let s = n.to_string();
    let mut out = String::new();
    for (i, c) in s.chars().enumerate() {
        if i > 0 && (s.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(c);
    }
    out
}
