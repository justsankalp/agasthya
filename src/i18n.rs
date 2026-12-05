//! English / Tamil. UI text is written inline as `st.tx("English", "தமிழ்")`;
//! this module holds language-aware formatting shared across screens.
use serde::{Deserialize, Serialize};

use crate::util::{days_ago, parse_ymd};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum Lang {
    #[default]
    En,
    Ta,
}

impl Lang {
    pub fn code(self) -> &'static str {
        match self {
            Lang::En => "en",
            Lang::Ta => "ta",
        }
    }
}

const MONTHS_EN: [&str; 12] = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"];
const MONTHS_TA: [&str; 12] = ["ஜன.", "பிப்.", "மார்.", "ஏப்.", "மே", "ஜூன்", "ஜூலை", "ஆக.", "செப்.", "அக்.", "நவ.", "டிச."];

pub fn month(lang: Lang, m: u32) -> &'static str {
    let i = (m.clamp(1, 12) - 1) as usize;
    match lang {
        Lang::En => MONTHS_EN[i],
        Lang::Ta => MONTHS_TA[i],
    }
}

/// "6 Nov 2026" / "6 நவ. 2026"
pub fn fmt_date(lang: Lang, iso: &str) -> String {
    match parse_ymd(iso) {
        Some((y, m, d)) => format!("{d} {} {y}", month(lang, m)),
        None => iso.to_string(),
    }
}

/// "6 Nov"
pub fn fmt_short(lang: Lang, iso: &str) -> String {
    match parse_ymd(iso) {
        Some((_, m, d)) => format!("{d} {}", month(lang, m)),
        None => iso.to_string(),
    }
}

/// "today", "yesterday", "12 days ago"
pub fn rel_day(lang: Lang, iso: &str) -> String {
    let d = days_ago(iso);
    match (lang, d) {
        (Lang::En, 0) => "today".into(),
        (Lang::En, 1) => "yesterday".into(),
        (Lang::En, d) if d < 0 => format!("in {} days", -d),
        (Lang::En, d) => format!("{d} days ago"),
        (Lang::Ta, 0) => "இன்று".into(),
        (Lang::Ta, 1) => "நேற்று".into(),
        (Lang::Ta, d) if d < 0 => format!("{} நாட்களில்", -d),
        (Lang::Ta, d) => format!("{d} நாட்களுக்கு முன்"),
    }
}

/// Meeting topics are stored in English so the data stays consistent; shown translated.
pub fn topic_label(lang: Lang, topic: &str) -> String {
    if lang == Lang::En {
        return topic.to_string();
    }
    match topic {
        "Crop advisory" => "பயிர் ஆலோசனை",
        "Input supply" => "இடுபொருள் விநியோகம்",
        "Market linkage" => "சந்தை இணைப்பு",
        "Training" => "பயிற்சி",
        "Share collection" => "பங்குத் தொகை வசூல்",
        "General" => "பொது",
        other => other,
    }
    .to_string()
}

pub fn category_label(lang: Lang, c: &str) -> String {
    if lang == Lang::En {
        return c.to_string();
    }
    match c {
        "Marginal Farmer" => "குறு விவசாயி",
        "Small Farmer" => "சிறு விவசாயி",
        "Big Farmer" => "பெரு விவசாயி",
        "Landless Farmer" => "நிலமற்ற விவசாயி",
        other => other,
    }
    .to_string()
}
