use leptos::prelude::*;
use std::collections::HashMap;
use std::sync::Arc;

use super::{icon, open_dialog, FarmerRow, Topbar};
use crate::model::short_fig;
use crate::search::{search, Idx};
use crate::state::{use_st, Dialog};

const SHOW: usize = 60;

#[component]
pub fn Farmers() -> impl IntoView {
    let st = use_st();
    let q = RwSignal::new(String::new());
    let fig = RwSignal::new(String::new());

    let list = Memo::new(move |_| {
        let qv = q.get();
        let g = fig.get();
        st.dir.with(|d| {
            let mut v: Vec<Arc<Idx>> = if qv.trim().is_empty() {
                let mut all = d.all.clone();
                all.sort_by_key(|x| x.f.name.to_lowercase());
                all
            } else {
                search(&d.all, &qv, 1000)
            };
            if !g.is_empty() {
                v.retain(|x| x.f.fig == g);
            }
            v
        })
    });
    let counts = Memo::new(move |_| {
        let mut c: HashMap<String, usize> = HashMap::new();
        st.meetings.with(|ms| {
            for m in ms.iter().filter(|m| !m.deleted) {
                for id in m.present_ids() {
                    *c.entry(id.clone()).or_default() += 1;
                }
            }
        });
        c
    });
    let profile = Callback::new(move |id: String| open_dialog(st, Dialog::Profile(id)));

    let rows = move || {
        let l = list.get();
        let c = counts.get();
        if l.is_empty() {
            return view! {
                <div class="empty">
                    <b>{st.tx("No farmer found", "விவசாயி கிடைக்கவில்லை")}</b>
                    {st.tx(
                        "Try part of the name, the last digits of the mobile number, or the folio no.",
                        "பெயரின் ஒரு பகுதி, கைபேசியின் கடைசி இலக்கங்கள் அல்லது ஃபோலியோ எண்ணை முயற்சிக்கவும்.",
                    )}
                </div>
            }
            .into_any();
        }
        let (shown, total) = (l.len().min(SHOW), l.len());
        let info = st.pick(
            format!("Showing {shown} of {total}"),
            format!("{total}-இல் {shown} காட்டப்படுகிறது"),
            format!("{total} ರಲ್ಲಿ {shown} ತೋರಿಸಲಾಗಿದೆ"),
        );
        view! {
            <p class="muted info">{info}</p>
            <div class="flist">
                {l
                    .iter()
                    .take(SHOW)
                    .map(|x| {
                        let n = c.get(&x.f.id).copied().unwrap_or(0);
                        let badge = st.pick(format!("{n} mtg"), format!("{n} கூட்டம்"), format!("{n} ಸಭೆ"));
                        view! { <FarmerRow x=x.clone() on_click=profile check=false show_fig=true right=Some(badge) /> }
                    })
                    .collect_view()}
            </div>
        }
        .into_any()
    };

    view! {
        <Topbar active="farmers" />
        <main class="wrap narrow">
            <section class="hero compact">
                <div>
                    <h1>{move || st.tx("Farmers", "விவசாயிகள்")}</h1>
                    <p class="lede">
                        {move || {
                            let n = st.dir.with(|d| d.all.len());
                            let k = st.farmers.with(|v| v.len());
                            let fpo = st.fpo_name();
                            if k == 0 {
                                st.pick(format!("{n} in {fpo}"), format!("{fpo}: {n} பேர்"), format!("{fpo}: {n} ರೈತರು"))
                            } else {
                                st.pick(
                                    format!("{n} in {fpo} · {k} added at meetings"),
                                    format!("{fpo}: {n} பேர் · கூட்டங்களில் {k} பேர் சேர்ப்பு"),
                                    format!("{fpo}: {n} ರೈತರು · ಸಭೆಗಳಲ್ಲಿ {k} ಮಂದಿ ಸೇರ್ಪಡೆ"),
                                )
                            }
                        }}
                    </p>
                </div>
            </section>
            <div class="ftools">
                <label class="search">
                    {icon("search")}
                    <input
                        type="search"
                        autocomplete="off"
                        spellcheck="false"
                        placeholder=move || st.tx("Search name, mobile no. or folio", "பெயர், கைபேசி எண் அல்லது ஃபோலியோ")
                        aria-label=move || st.tx("Search farmers", "விவசாயிகளைத் தேடு")
                        prop:value=move || q.get()
                        on:input=move |ev| q.set(event_target_value(&ev))
                    />
                </label>
                <select class="inp" aria-label="FIG" on:change=move |ev| fig.set(event_target_value(&ev))>
                    <option value="">{move || st.tx("All FIGs", "அனைத்து FIG")}</option>
                    {move || st.dir.with(|d| d.figs.iter().map(|g| view! { <option value=g.clone()>{short_fig(g).to_string()}</option> }).collect_view())}
                </select>
            </div>
            {rows}
        </main>
    }
}
