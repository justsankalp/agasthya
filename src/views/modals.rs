use leptos::html;
use leptos::prelude::*;
use std::sync::Arc;

use super::{folio_label, icon};
use crate::i18n::{category_label, fmt_date, pick, rel_day, topic_label};
use crate::model::{short_fig, Farmer, TOPICS};
use crate::search::{norm, search, Idx};
use crate::state::{use_st, Dialog};
use crate::util::{self, digits, now_iso, today};

#[component]
pub fn ModalHost() -> impl IntoView {
    let st = use_st();
    move || {
        st.dialog.get().map(|d| {
            let body = match d {
                Dialog::NewMeeting(preset) => view! { <NewMeeting preset=preset /> }.into_any(),
                Dialog::NewFarmer { meeting, prefill } => view! { <NewFarmer meeting=meeting prefill=prefill /> }.into_any(),
                Dialog::Profile(id) => view! { <Profile id=id /> }.into_any(),
            };
            view! {
                <div class="overlay" on:click=move |_| st.dialog.set(None)>
                    <div class="modal" role="dialog" aria-modal="true" on:click=|ev| ev.stop_propagation()>
                        {body}
                    </div>
                </div>
            }
        })
    }
}

#[component]
fn ModalHead(title: Signal<String>) -> impl IntoView {
    let st = use_st();
    view! {
        <div class="dlg-h">
            <h2>{move || title.get()}</h2>
            <button type="button" class="iconbtn" aria-label=move || st.tx("Close", "மூடு") on:click=move |_| st.dialog.set(None)>
                {icon("x")}
            </button>
        </div>
    }
}

/* ---------------- start a meeting ---------------- */

#[component]
fn NewMeeting(preset: Option<String>) -> impl IntoView {
    let st = use_st();
    let fig = RwSignal::new(preset.clone().unwrap_or_default());
    let fq = RwSignal::new(String::new());
    let date = RwSignal::new(today());
    let chip = RwSignal::new(String::new());
    let custom = RwSignal::new(String::new());
    let search_ref = NodeRef::<html::Input>::new();
    let had_preset = preset.is_some();
    Effect::new(move |_| {
        if let Some(el) = search_ref.get() {
            if !had_preset {
                let _ = el.focus();
            }
        }
    });

    let list = move || {
        let qn = norm(&fq.get());
        let dir = st.dir.get();
        let lang = st.lang();
        let last_met = |g: &str| {
            st.meetings.with(|ms| ms.iter().filter(|m| !m.deleted && m.fig == g).map(|m| m.date.clone()).max())
        };
        let opts: Vec<&String> = dir
            .figs
            .iter()
            .filter(|g| qn.is_empty() || norm(g).contains(&qn) || dir.members(g).iter().any(|x| norm(&x.f.village).contains(&qn)))
            .collect();
        if opts.is_empty() {
            return view! {
                <div class="empty">
                    <b>{st.tx("No FIG matches", "பொருந்தும் FIG இல்லை")}</b>
                </div>
            }
            .into_any();
        }
        opts.into_iter()
            .map(|g| {
                let g2 = g.clone();
                let n = dir.members(g).len();
                let lm = last_met(g);
                let line1 = pick(lang, format!("{n} members"), format!("{n} உறுப்பினர்கள்"), format!("{n} ಸದಸ್ಯರು"));
                let line2 = match lm {
                    Some(d) => {
                        let r = rel_day(lang, &d);
                        pick(lang, format!("met {r}"), format!("{r} சந்திப்பு"), format!("{r} ಸಭೆ"))
                    }
                    None => st.tx("not met yet", "சந்திக்கவில்லை").to_string(),
                };
                view! {
                    <button
                        type="button"
                        class="figopt"
                        role="option"
                        aria-selected=move || (fig.get() == g2).to_string()
                        on:click={
                            let g = g.clone();
                            move |_| fig.set(g.clone())
                        }
                    >
                        <b>{short_fig(g).to_string()}</b>
                        <small>{line1}<br />{line2}</small>
                    </button>
                }
            })
            .collect_view()
            .into_any()
    };

    let submit = move |ev: leptos::ev::SubmitEvent| {
        ev.prevent_default();
        let (g, d) = (fig.get_untracked(), date.get_untracked());
        if g.is_empty() || d.is_empty() {
            return;
        }
        let existing = st.meetings.with_untracked(|ms| ms.iter().find(|m| !m.deleted && m.fig == g && m.date == d).map(|m| m.id.clone()));
        if let Some(id) = existing {
            util::set_hash(&format!("#/meeting/{id}"));
            st.notify(
                st.tx(
                    "This FIG already has a meeting on this date. Opened it.",
                    "இந்த தேதியில் இந்த FIG கூட்டம் ஏற்கனவே உள்ளது. அதைத் திறந்துள்ளோம்.",
                )
                .to_string(),
                None,
            );
            return;
        }
        let topic = if custom.get_untracked().trim().is_empty() { chip.get_untracked() } else { custom.get_untracked().trim().to_string() };
        let id = st.create_meeting(g, d, topic);
        util::set_hash(&format!("#/meeting/{id}"));
    };

    view! {
        <form class="dlg" on:submit=submit novalidate>
            <ModalHead title=Signal::derive(move || st.tx("Start a meeting", "கூட்டத்தைத் தொடங்கு").to_string()) />
            <div class="dlg-b">
                <div class="fld">
                    <span>{move || st.tx("Which FIG?", "எந்த FIG?")}</span>
                    <label class="search sm">
                        {icon("search")}
                        <input
                            node_ref=search_ref
                            type="search"
                            autocomplete="off"
                            placeholder=move || st.tx("Type FIG or village name", "FIG அல்லது கிராமப் பெயர்")
                            aria-label=move || st.tx("Search FIGs", "FIG தேடு")
                            prop:value=move || fq.get()
                            on:input=move |ev| fq.set(event_target_value(&ev))
                        />
                    </label>
                    <div class="figpick" role="listbox">{list}</div>
                </div>
                <label class="fld">
                    <span>{move || st.tx("Date", "தேதி")}</span>
                    <input class="inp" type="date" required prop:value=move || date.get() on:input=move |ev| date.set(event_target_value(&ev)) />
                </label>
                <div class="fld">
                    <span>
                        {move || st.tx("Topic", "தலைப்பு")}
                        " "
                        <em>{move || st.tx("(optional)", "(விருப்பம்)")}</em>
                    </span>
                    <div class="chips">
                        {TOPICS
                            .iter()
                            .map(|t| {
                                let t = *t;
                                view! {
                                    <button
                                        type="button"
                                        class="chip"
                                        aria-pressed=move || (chip.get() == t).to_string()
                                        on:click=move |_| {
                                            chip.update(|c| *c = if c == t { String::new() } else { t.to_string() });
                                            custom.set(String::new());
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
                        on:input=move |ev| {
                            custom.set(event_target_value(&ev));
                            chip.set(String::new());
                        }
                    />
                </div>
            </div>
            <div class="dlg-f">
                <button type="button" class="btn" on:click=move |_| st.dialog.set(None)>
                    {move || st.tx("Cancel", "ரத்து")}
                </button>
                <button type="submit" class="btn primary" disabled=move || fig.get().is_empty()>
                    {move || st.tx("Take attendance", "வருகை எடு")}
                </button>
            </div>
        </form>
    }
}

/* ---------------- register a new farmer ---------------- */

#[component]
fn NewFarmer(meeting: String, prefill: String) -> impl IntoView {
    let st = use_st();
    let meeting = StoredValue::new(meeting);
    let meeting_fig = st.meetings.with_untracked(|ms| ms.iter().find(|m| m.id == meeting.get_value()).map(|m| m.fig.clone())).unwrap_or_default();
    let is_digits = !prefill.trim().is_empty() && prefill.chars().all(|c| c.is_ascii_digit() || " +-".contains(c));
    let name = RwSignal::new(if is_digits { String::new() } else { prefill.clone() });
    let phone = RwSignal::new(if is_digits { digits(&prefill) } else { String::new() });
    let father = RwSignal::new(String::new());
    let village = RwSignal::new(String::new());
    let gender = RwSignal::new("M".to_string());
    let fig = RwSignal::new(meeting_fig.clone());
    let name_err = RwSignal::new(false);
    let phone_err = RwSignal::new(false);
    let name_ref = NodeRef::<html::Input>::new();
    let phone_ref = NodeRef::<html::Input>::new();
    let focus_phone = !prefill.trim().is_empty() && !is_digits;
    Effect::new(move |_| {
        let target = if focus_phone { phone_ref.get() } else { name_ref.get() };
        if let Some(el) = target {
            let _ = el.focus();
        }
    });

    let dupes = Memo::new(move |_| {
        let p = digits(&phone.get());
        let n = name.get();
        let dir = st.dir.get();
        let mut hits: Vec<(Arc<Idx>, bool)> = vec![];
        if p.len() >= 10 {
            let p10 = &p[p.len() - 10..];
            for x in &dir.all {
                if x.f.phones.iter().any(|q| q == p10) {
                    hits.push((x.clone(), true));
                }
            }
        }
        if n.trim().len() >= 3 {
            for x in search(&dir.all, &n, 3) {
                if !hits.iter().any(|(h, _)| h.f.id == x.f.id) {
                    hits.push((x, false));
                }
            }
        }
        hits.truncate(4);
        hits
    });

    let pick_existing = move |fid: String| {
        let m = meeting.get_value();
        let nm = st.dir.with_untracked(|d| d.name(&fid));
        st.set_present(&m, &fid, true);
        st.meeting_q.set(String::new());
        st.dialog.set(None);
        st.notify(st.pick(format!("Marked present: {nm}"), format!("வருகை பதிவு: {nm}"), format!("ಹಾಜರಿ ಗುರುತಿಸಲಾಗಿದೆ: {nm}")), None);
    };

    let submit = move |ev: leptos::ev::SubmitEvent| {
        ev.prevent_default();
        let n = name.get_untracked().split_whitespace().collect::<Vec<_>>().join(" ");
        let mut p = digits(&phone.get_untracked());
        if p.len() == 12 && p.starts_with("91") {
            p = p[2..].to_string();
        }
        let bad_name = n.is_empty();
        let bad_phone = !p.is_empty() && !(p.len() == 10 && p.starts_with(['6', '7', '8', '9']));
        name_err.set(bad_name);
        phone_err.set(bad_phone);
        if bad_name {
            if let Some(el) = name_ref.get_untracked() {
                let _ = el.focus();
            }
            return;
        }
        if bad_phone {
            if let Some(el) = phone_ref.get_untracked() {
                let _ = el.focus();
            }
            return;
        }
        let v = village.get_untracked().trim().to_string();
        let mut chars = v.chars();
        let v = chars.next().map(|c| c.to_uppercase().chain(chars).collect::<String>()).unwrap_or_default();
        let f = Farmer {
            id: format!("tmp-{}", util::uid()),
            name: n.clone(),
            father: father.get_untracked().trim().to_string(),
            phones: if p.is_empty() { vec![] } else { vec![p] },
            gender: gender.get_untracked(),
            village: v,
            fig: fig.get_untracked(),
            joined: Some(today()),
            is_new: true,
            pending: true,
            added_by: st.organizer(),
            added_in: meeting.get_value(),
            created_at: now_iso(),
            ..Default::default()
        };
        let fid = f.id.clone();
        st.add_farmer(f);
        st.set_present(&meeting.get_value(), &fid, true);
        st.meeting_q.set(String::new());
        st.dialog.set(None);
        st.notify(
            st.pick(format!("Added {n} and marked present"), format!("{n} சேர்க்கப்பட்டு வருகை பதிவானது"), format!("{n} ಸೇರಿಸಲಾಗಿದೆ, ಹಾಜರಿ ಗುರುತಿಸಲಾಗಿದೆ")),
            None,
        );
    };

    view! {
        <form class="dlg" on:submit=submit novalidate>
            <ModalHead title=Signal::derive(move || st.tx("New farmer", "புதிய விவசாயி").to_string()) />
            <div class="dlg-b">
                <p class="hint">
                    {move || st.tx(
                        "They will be added to this FPO and marked present. The folio number is given when this phone syncs.",
                        "இவர் இந்த FPO பட்டியலில் சேர்க்கப்பட்டு வருகை பதிவாகும். கைபேசி ஒத்திசைக்கும்போது ஃபோலியோ எண் வழங்கப்படும்.",
                    )}
                </p>
                <label class="fld">
                    <span>{move || st.tx("Farmer name", "விவசாயி பெயர்")}</span>
                    <input
                        node_ref=name_ref
                        class="inp"
                        autocomplete="off"
                        autocapitalize="words"
                        aria-invalid=move || name_err.get().to_string()
                        prop:value=move || name.get()
                        on:input=move |ev| name.set(event_target_value(&ev))
                    />
                    <Show when=move || name_err.get()>
                        <span class="err">{move || st.tx("Enter the farmer's name", "விவசாயியின் பெயரை உள்ளிடவும்")}</span>
                    </Show>
                </label>
                <label class="fld">
                    <span>
                        {move || st.tx("Mobile number", "கைபேசி எண்")}
                        " "
                        <em>{move || st.tx("(recommended)", "(பரிந்துரைக்கப்படுகிறது)")}</em>
                    </span>
                    <input
                        node_ref=phone_ref
                        class="inp"
                        type="tel"
                        inputmode="numeric"
                        maxlength="14"
                        autocomplete="off"
                        placeholder=move || st.tx("10-digit mobile", "10 இலக்க எண்")
                        aria-invalid=move || phone_err.get().to_string()
                        prop:value=move || phone.get()
                        on:input=move |ev| phone.set(event_target_value(&ev))
                    />
                    <Show when=move || phone_err.get()>
                        <span class="err">{move || st.tx("Mobile number should be 10 digits", "கைபேசி எண் 10 இலக்கங்களாக இருக்க வேண்டும்")}</span>
                    </Show>
                </label>
                {move || {
                    let hs = dupes.get();
                    (!hs.is_empty())
                        .then(|| {
                            let mid = meeting.get_value();
                            view! {
                                <div class="dupes">
                                    <b>{st.tx("Already registered? Check before adding", "ஏற்கனவே பதிவு செய்தவரா? சேர்க்கும் முன் சரிபார்க்கவும்")}</b>
                                    {hs
                                        .into_iter()
                                        .map(|(x, same_phone)| {
                                            let why = if same_phone {
                                                st.tx("Same mobile number", "அதே கைபேசி எண்")
                                            } else {
                                                st.tx("Similar name", "ஒத்த பெயர்")
                                            };
                                            let detail = [
                                                (!x.f.father.is_empty()).then(|| format!("c/o {}", x.f.father)),
                                                (!x.f.village.is_empty()).then(|| x.f.village.clone()),
                                                Some(short_fig(&x.f.fig).to_string()),
                                            ]
                                            .into_iter()
                                            .flatten()
                                            .collect::<Vec<_>>()
                                            .join(" · ");
                                            let present = st.is_present_untracked(&mid, &x.f.id);
                                            let fid = x.f.id.clone();
                                            view! {
                                                <div class="dupe">
                                                    <div>
                                                        <strong>{x.f.name.clone()}</strong>
                                                        <small>{format!("{why} · {detail}")}</small>
                                                    </div>
                                                    <button type="button" class="btn sm" disabled=present on:click=move |_| pick_existing(fid.clone())>
                                                        {if present { st.tx("Present", "வந்துள்ளார்") } else { st.tx("Mark present", "வருகை பதிவு") }}
                                                    </button>
                                                </div>
                                            }
                                        })
                                        .collect_view()}
                                </div>
                            }
                        })
                }}
                <label class="fld">
                    <span>
                        {move || st.tx("Father / husband name", "தந்தை / கணவர் பெயர்")}
                        " "
                        <em>{move || st.tx("(optional)", "(விருப்பம்)")}</em>
                    </span>
                    <input class="inp" autocomplete="off" autocapitalize="words" prop:value=move || father.get() on:input=move |ev| father.set(event_target_value(&ev)) />
                </label>
                <div class="row2">
                    <div class="fld">
                        <span>{move || st.tx("Gender", "பாலினம்")}</span>
                        <div class="seg" role="radiogroup">
                            <button type="button" role="radio" aria-checked=move || (gender.get() == "M").to_string() on:click=move |_| gender.set("M".into())>
                                {move || st.tx("Male", "ஆண்")}
                            </button>
                            <button type="button" role="radio" aria-checked=move || (gender.get() == "F").to_string() on:click=move |_| gender.set("F".into())>
                                {move || st.tx("Female", "பெண்")}
                            </button>
                        </div>
                    </div>
                    <label class="fld">
                        <span>{move || st.tx("Village", "கிராமம்")}</span>
                        <input
                            class="inp"
                            list="villages"
                            autocomplete="off"
                            autocapitalize="words"
                            prop:value=move || village.get()
                            on:input=move |ev| village.set(event_target_value(&ev))
                        />
                    </label>
                </div>
                <datalist id="villages">{st.dir.with_untracked(|d| d.villages.iter().map(|v| view! { <option value=v.clone()></option> }).collect_view())}</datalist>
                <label class="fld">
                    <span>"FIG"</span>
                    <select class="inp" on:change=move |ev| fig.set(event_target_value(&ev))>
                        {st.dir.with_untracked(|d| {
                            d.figs.iter().map(|g| view! { <option value=g.clone() selected=*g == meeting_fig>{g.clone()}</option> }).collect_view()
                        })}
                    </select>
                </label>
            </div>
            <div class="dlg-f">
                <button type="button" class="btn" on:click=move |_| st.dialog.set(None)>
                    {move || st.tx("Cancel", "ரத்து")}
                </button>
                <button type="submit" class="btn primary">
                    {move || st.tx("Add & mark present", "சேர்த்து வருகை பதிவு")}
                </button>
            </div>
        </form>
    }
}

/* ---------------- farmer profile ---------------- */

#[component]
fn Profile(id: String) -> impl IntoView {
    let st = use_st();
    let Some(x) = st.dir.with_untracked(|d| d.by_id.get(&id).cloned()) else {
        return ().into_any();
    };
    let x2 = x.clone();
    let facts = move || {
        let lang = st.lang();
        let f = &x2.f;
        let rows: Vec<(&'static str, String)> = vec![
            (st.tx("Folio no.", "ஃபோலியோ எண்"), folio_label(st, &x2)),
            ("c/o", f.father.clone()),
            ("FIG", f.fig.clone()),
            (st.tx("Village", "கிராமம்"), f.village.clone()),
            (st.tx("Panchayat", "ஊராட்சி"), f.panchayat.clone()),
            (st.tx("Mobile", "கைபேசி"), f.phones.join(", ")),
            (
                st.tx("Gender", "பாலினம்"),
                if f.gender == "F" { st.tx("Female", "பெண்") } else { st.tx("Male", "ஆண்") }.to_string(),
            ),
            (st.tx("Age", "வயது"), f.age.map(|a| a.to_string()).unwrap_or_default()),
            (
                st.tx("Land", "நிலம்"),
                f.acres.map(|a| pick(lang, format!("{a} acres"), format!("{a} ஏக்கர்"), format!("{a} ಎಕರೆ"))).unwrap_or_default(),
            ),
            (st.tx("Category", "வகை"), category_label(lang, &f.category)),
            (st.tx("Joined FPO", "FPO-வில் சேர்ந்தது"), f.joined.as_deref().map(|d| fmt_date(lang, d)).unwrap_or_default()),
        ];
        rows.into_iter()
            .filter(|(_, v)| !v.is_empty())
            .map(|(k, v)| view! { <dt>{k}</dt><dd>{v}</dd> })
            .collect_view()
    };
    let fid = x.f.id.clone();
    let history = move || {
        let lang = st.lang();
        let mut ms: Vec<_> = st.meetings.with(|ms| ms.iter().filter(|m| !m.deleted && m.is_present(&fid)).cloned().collect());
        ms.sort_by(|a, b| b.date.cmp(&a.date));
        let n = ms.len();
        let label = pick(lang, format!("Meetings attended ({n})"), format!("கலந்துகொண்ட கூட்டங்கள் ({n})"), format!("ಹಾಜರಾದ ಸಭೆಗಳು ({n})"));
        let body = if ms.is_empty() {
            view! { <p class="muted">{st.tx("No meetings attended yet.", "இதுவரை எந்தக் கூட்டத்திலும் கலந்துகொள்ளவில்லை.")}</p> }.into_any()
        } else {
            view! {
                <div class="hist">
                    {ms
                        .into_iter()
                        .map(|m| {
                            let t = if m.topic.is_empty() { String::new() } else { format!(" · {}", topic_label(lang, &m.topic)) };
                            view! {
                                <a href=format!("#/meeting/{}", m.id)>
                                    <span>{format!("{}{t}", short_fig(&m.fig))}</span>
                                    <span class="muted">{fmt_date(lang, &m.date)}</span>
                                </a>
                            }
                        })
                        .collect_view()}
                </div>
            }
            .into_any()
        };
        view! {
            <div class="fld">
                <span>{label}</span>
                {body}
            </div>
        }
    };
    let name = x.f.name.clone();
    let phone = x.f.phones.first().cloned();
    let is_new = x.f.is_new;
    view! {
        <div class="dlg">
            <ModalHead title=Signal::derive(move || name.clone()) />
            <div class="dlg-b">
                {is_new.then(|| view! { <span class="tag self-start">{move || st.tx("Registered at a meeting", "கூட்டத்தில் பதிவு செய்யப்பட்டவர்")}</span> })}
                <dl class="facts">{facts}</dl>
                {history}
            </div>
            <div class="dlg-f">
                {phone.map(|p| {
                    view! {
                        <a class="btn" href=format!("tel:{p}")>
                            {icon("phone")}
                            {move || st.tx("Call", "அழை")}
                        </a>
                    }
                })}
                <button type="button" class="btn primary" on:click=move |_| st.dialog.set(None)>
                    {move || st.tx("Close", "மூடு")}
                </button>
            </div>
        </div>
    }
    .into_any()
}
