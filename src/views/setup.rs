//! First-run steps: name + access key, then which FPO, then downloading its member list.
use leptos::prelude::*;

use super::{icon, LangToggle};
use crate::model::FpoInfo;
use crate::search::norm;
use crate::state::{use_st, SyncState};
use crate::util::is_online;

/// Who is using this phone, and the access key that unlocks the private data.
#[component]
pub fn Welcome() -> impl IntoView {
    let st = use_st();
    let (n0, k0) = st.settings.with_untracked(|s| (s.organizer.clone(), s.token.clone()));
    let from_link = !k0.is_empty();
    let name = RwSignal::new(n0);
    let key = RwSignal::new(k0);
    let name_err = RwSignal::new(false);
    let key_err = RwSignal::new(false);
    let submit = move |ev: leptos::ev::SubmitEvent| {
        ev.prevent_default();
        let n = name.get_untracked().trim().to_string();
        let k = key.get_untracked().trim().to_string();
        name_err.set(n.is_empty());
        key_err.set(k.is_empty());
        if n.is_empty() || k.is_empty() {
            return;
        }
        st.settings.update(|s| {
            s.organizer = n;
            s.token = k;
        });
        crate::sync::request(st);
    };
    view! {
        <main class="wrap narrow welcome">
            <div class="welcome-top">
                <span class="logo big">{icon("leaf")}</span>
                <LangToggle />
            </div>
            <h1>{move || st.tx("FIG meetings", "FIG கூட்டங்கள்")}</h1>
            <p class="lede">{move || st.tx("Attendance and minutes for Farmer Interest Groups", "உழவர் ஆர்வக் குழுக் கூட்டங்களின் வருகையும் கூட்டக் குறிப்பும்")}</p>
            <form class="card stack" on:submit=submit novalidate>
                <label class="fld">
                    <span>{move || st.tx("Your name", "உங்கள் பெயர்")}</span>
                    <input class="inp" autocomplete="name" autocapitalize="words" prop:value=move || name.get() on:input=move |ev| name.set(event_target_value(&ev)) />
                    <span class="hint">{move || st.tx("Saved with every attendance and minutes you record.", "நீங்கள் பதியும் வருகை, கூட்டக் குறிப்புடன் சேமிக்கப்படும்.")}</span>
                    <Show when=move || name_err.get()>
                        <span class="err">{move || st.tx("Please enter your name", "உங்கள் பெயரை உள்ளிடவும்")}</span>
                    </Show>
                </label>
                {if from_link {
                    view! {
                        <p class="okline">
                            {icon("lock")}
                            {move || st.tx("Access key received from your setup link.", "அமைவு இணைப்பிலிருந்து அணுகல் சாவி பெறப்பட்டது.")}
                        </p>
                    }
                        .into_any()
                } else {
                    view! {
                        <label class="fld">
                            <span>
                                {move || st.tx("Access key", "அணுகல் சாவி")}
                                " "
                                <em>{move || st.tx("(from your coordinator)", "(ஒருங்கிணைப்பாளரிடம் பெறவும்)")}</em>
                            </span>
                            <input class="inp" type="password" autocomplete="off" spellcheck="false" prop:value=move || key.get() on:input=move |ev| key.set(event_target_value(&ev)) />
                            <span class="hint">
                                {move || st.tx(
                                    "Farmer details are private. The key lets this phone read and save them. Or open the setup link your coordinator sent.",
                                    "விவசாயிகளின் விவரங்கள் தனிப்பட்டவை. இந்தச் சாவி மூலமே இந்த கைபேசி அவற்றைப் படித்துச் சேமிக்க முடியும். அல்லது ஒருங்கிணைப்பாளர் அனுப்பிய அமைவு இணைப்பைத் திறக்கவும்.",
                                )}
                            </span>
                            <Show when=move || key_err.get()>
                                <span class="err">{move || st.tx("Enter the access key", "அணுகல் சாவியை உள்ளிடவும்")}</span>
                            </Show>
                        </label>
                    }
                        .into_any()
                }}
                <button type="submit" class="btn primary lg">{move || st.tx("Continue", "தொடரவும்")}</button>
            </form>
        </main>
    }
}

/// What the sync is doing, for the setup screens.
#[component]
fn ConnectState(waiting_en: &'static str, waiting_ta: &'static str) -> impl IntoView {
    let st = use_st();
    let forget_key = move |_| {
        st.settings.update(|s| s.token.clear());
    };
    move || {
        match st.sync.get() {
            SyncState::Error(e) => {
                let bad_key = e.contains("key");
                view! {
                    <div class="card stack">
                        <p class="err">{e}</p>
                        <div class="row-end">
                            {bad_key
                                .then(|| {
                                    view! {
                                        <button type="button" class="btn" on:click=forget_key>
                                            {move || st.tx("Enter a different key", "வேறு சாவியை உள்ளிடு")}
                                        </button>
                                    }
                                })}
                            <button type="button" class="btn primary" on:click=move |_| crate::sync::request(st)>
                                {move || st.tx("Try again", "மீண்டும் முயற்சி")}
                            </button>
                        </div>
                    </div>
                }
                    .into_any()
            }
            _ if !is_online() => {
                view! {
                    <div class="card stack">
                        <p>
                            <b>{move || st.tx("No internet", "இணையம் இல்லை")}</b>
                        </p>
                        <p class="muted">
                            {move || st.tx(
                                "Connect once to download the farmer list. After that the app works without internet.",
                                "விவசாயிகள் பட்டியலைப் பதிவிறக்க ஒருமுறை இணையத்தில் இணைக்கவும். அதன் பிறகு இணையமின்றியும் இயங்கும்.",
                            )}
                        </p>
                        <div class="row-end">
                            <button type="button" class="btn primary" on:click=move |_| crate::sync::request(st)>
                                {move || st.tx("Try again", "மீண்டும் முயற்சி")}
                            </button>
                        </div>
                    </div>
                }
                    .into_any()
            }
            _ => view! {
                <div class="loading" role="status">
                    <span class="spinner" aria-hidden="true"></span>
                    {move || st.tx(waiting_en, waiting_ta)}
                </div>
            }
                .into_any(),
        }
    }
}

/// Choose the FPO this phone works with.
#[component]
pub fn PickFpo() -> impl IntoView {
    let st = use_st();
    let q = RwSignal::new(String::new());
    let current = st.fpo_id();
    // already chosen (opened from Settings): offer Cancel; only suggested (setup link, older
    // version): offer to continue with it
    let chosen = st.settings.with_untracked(|s| s.fpo_chosen);
    let has_current = !current.is_empty() && chosen;
    let suggested = !current.is_empty() && !chosen;
    if st.fpos.with_untracked(Vec::is_empty) {
        crate::sync::request(st);
    }
    let pick = move |f: FpoInfo| {
        let cur = st.fpo_id();
        if f.id == cur {
            st.confirm_fpo();
            return;
        }
        let pend = st.pending_count_untracked();
        if pend > 0 {
            let n = st.fpo_name();
            let msg = st.pick(
                format!("{pend} changes in {n} are not uploaded yet. They stay on this phone and upload when you open {n} again. Switch anyway?"),
                format!("{n} இல் {pend} மாற்றங்கள் இன்னும் பதிவேற்றப்படவில்லை. அவை இந்த கைபேசியில் இருக்கும்; மீண்டும் {n} ஐத் திறக்கும்போது பதிவேறும். மாற்றவா?"),
                format!("{n} ನಲ್ಲಿ {pend} ಬದಲಾವಣೆಗಳು ಇನ್ನೂ ಅಪ್‌ಲೋಡ್ ಆಗಿಲ್ಲ. ಅವು ಈ ಫೋನ್‌ನಲ್ಲೇ ಇರುತ್ತವೆ; ಮತ್ತೆ {n} ತೆರೆದಾಗ ಅಪ್‌ಲೋಡ್ ಆಗುತ್ತವೆ. ಬದಲಿಸಬೇಕೇ?"),
            );
            if !crate::util::confirm(&msg) {
                return;
            }
        }
        st.switch_fpo(&f.id);
    };
    let list = move || {
        let qn = norm(&q.get());
        let all = st.fpos.get();
        if all.is_empty() {
            return view! { <ConnectState waiting_en="Connecting to the FPO data…" waiting_ta="FPO தரவுடன் இணைக்கிறது…" /> }.into_any();
        }
        let lang = st.lang();
        let mut clusters: Vec<String> = all.iter().map(|f| f.cluster.clone()).collect();
        clusters.dedup();
        clusters
            .into_iter()
            .map(|c| {
                let items: Vec<FpoInfo> = all
                    .iter()
                    .filter(|f| f.cluster == c && (qn.is_empty() || norm(&format!("{} {}", f.name, f.cluster)).contains(&qn)))
                    .cloned()
                    .collect();
                (!items.is_empty()).then(|| {
                    view! {
                        <section class="fpogroup">
                            <h2>{c.clone()}</h2>
                            <div class="fpolist">
                                {items
                                    .into_iter()
                                    .map(|f| {
                                        let on = f.id == st.fpo_id();
                                        let (a, b, c) = (f.farmers, f.figs, f.villages);
                                        let sub = crate::i18n::pick(
                                            lang,
                                            format!("{a} farmers · {b} FIGs · {c} villages"),
                                            format!("{a} விவசாயிகள் · {b} FIG · {c} கிராமங்கள்"),
                                            format!("{a} ರೈತರು · {b} FIG · {c} ಗ್ರಾಮಗಳು"),
                                        );
                                        let name = f.name.clone();
                                        view! {
                                            <button type="button" class="fpoopt" aria-pressed=on.to_string() on:click=move |_| pick(f.clone())>
                                                <b>{name}</b>
                                                <small>{sub}</small>
                                            </button>
                                        }
                                    })
                                    .collect_view()}
                            </div>
                        </section>
                    }
                })
            })
            .collect_view()
            .into_any()
    };
    view! {
        <main class="wrap narrow welcome">
            <div class="welcome-top">
                <span class="logo big">{icon("leaf")}</span>
                <LangToggle />
            </div>
            <h1>{move || st.tx("Which FPO do you work with?", "நீங்கள் எந்த FPO-வில் பணியாற்றுகிறீர்கள்?")}</h1>
            <p class="lede">
                {move || st.tx(
                    "Only this FPO's farmer list is kept on the phone. You can change it later in Settings.",
                    "இந்த FPO-வின் விவசாயிகள் பட்டியல் மட்டுமே கைபேசியில் இருக்கும். பின்னர் அமைப்புகளில் மாற்றலாம்.",
                )}
            </p>
            {suggested
                .then(|| {
                    view! {
                        <div class="card stack suggest">
                            <p class="muted">
                                {move || st.tx("Suggested by your setup link or earlier use of this app:", "உங்கள் அமைவு இணைப்பு அல்லது இந்தச் செயலியின் முந்தைய பயன்பாட்டின்படி பரிந்துரை:")}
                            </p>
                            <button type="button" class="btn primary" on:click=move |_| st.confirm_fpo()>
                                {move || {
                                    let n = st.fpo_name();
                                    st.pick(format!("Continue with {n} FPO"), format!("{n} FPO உடன் தொடர்"), format!("{n} FPO ನೊಂದಿಗೆ ಮುಂದುವರಿಸಿ"))
                                }}
                            </button>
                            <p class="muted">
                                {move || {
                                    let n2 = st.fpo_name();
                                    st.pick(
                                    format!("Not {n2}? Choose your FPO below."),
                                    format!("{n2} இல்லையா? கீழே உங்கள் FPO-வைத் தேர்ந்தெடுக்கவும்."),
                                    format!("{n2} ಅಲ್ಲವೇ? ಕೆಳಗೆ ನಿಮ್ಮ FPO ಆಯ್ಕೆ ಮಾಡಿ."),
                                    )
                                }}
                            </p>
                        </div>
                    }
                })}
            <label class="search">
                {icon("search")}
                <input
                    type="search"
                    autocomplete="off"
                    placeholder=move || st.tx("Search FPO", "FPO தேடு")
                    aria-label=move || st.tx("Search FPO", "FPO தேடு")
                    prop:value=move || q.get()
                    on:input=move |ev| q.set(event_target_value(&ev))
                />
            </label>
            {list}
            {has_current
                .then(|| {
                    view! {
                        <div class="row-end">
                            <button type="button" class="btn" on:click=move |_| st.picking_fpo.set(false)>
                                {move || st.tx("Cancel", "ரத்து")}
                            </button>
                        </div>
                    }
                })}
        </main>
    }
}

/// Waiting for the chosen FPO's member list.
#[component]
pub fn Loading() -> impl IntoView {
    let st = use_st();
    crate::sync::request(st);
    view! {
        <main class="wrap narrow welcome">
            <div class="welcome-top">
                <span class="logo big">{icon("leaf")}</span>
                <LangToggle />
            </div>
            <h1>{move || format!("{} FPO", st.fpo_name())}</h1>
            <ConnectState waiting_en="Downloading the farmer list…" waiting_ta="விவசாயிகள் பட்டியலைப் பதிவிறக்குகிறது…" />
            <div class="row-end">
                <button type="button" class="btn ghost" on:click=move |_| st.picking_fpo.set(true)>
                    {move || st.tx("Choose a different FPO", "வேறு FPO-வைத் தேர்ந்தெடு")}
                </button>
            </div>
        </main>
    }
}
