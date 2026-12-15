//! English / Tamil / Kannada. UI text is written inline as `st.tx("English", "தமிழ்")`; Kannada
//! comes from the table in `kn.rs`, keyed by the English text. Text built with numbers uses
//! `pick(lang, en, ta, kn)`. This module also holds language-aware dates and labels.
use serde::{Deserialize, Serialize};

use crate::util::{days_ago, parse_ymd};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum Lang {
    #[default]
    En,
    Ta,
    Kn,
}

impl Lang {
    pub fn code(self) -> &'static str {
        match self {
            Lang::En => "en",
            Lang::Ta => "ta",
            Lang::Kn => "kn",
        }
    }

    /// The language's own name, for the switch.
    pub fn native(self) -> &'static str {
        match self {
            Lang::En => "EN",
            Lang::Ta => "தமிழ்",
            Lang::Kn => "ಕನ್ನಡ",
        }
    }

    /// The local language for an FPO's cluster: NABARD-2 FPOs are in Karnataka, the rest (including
    /// NABARD-1) in Tamil Nadu.
    pub fn local_for(cluster: &str) -> Lang {
        if cluster.to_uppercase().replace([' ', '-'], "") == "NABARD2" {
            Lang::Kn
        } else {
            Lang::Ta
        }
    }
}

/// A fixed UI text in `lang`: English, the given Tamil, or Kannada from the table (English if missing).
pub fn tr(lang: Lang, en: &'static str, ta: &'static str) -> &'static str {
    match lang {
        Lang::En => en,
        Lang::Ta => ta,
        Lang::Kn => crate::kn::text(en).unwrap_or(en),
    }
}

/// Choose between three already-built versions of a text.
pub fn pick<T>(lang: Lang, en: T, ta: T, kn: T) -> T {
    match lang {
        Lang::En => en,
        Lang::Ta => ta,
        Lang::Kn => kn,
    }
}

const MONTHS_EN: [&str; 12] = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"];
const MONTHS_TA: [&str; 12] = ["ஜன.", "பிப்.", "மார்.", "ஏப்.", "மே", "ஜூன்", "ஜூலை", "ஆக.", "செப்.", "அக்.", "நவ.", "டிச."];
const MONTHS_KN: [&str; 12] = ["ಜನ.", "ಫೆಬ್ರ.", "ಮಾರ್ಚ್", "ಏಪ್ರಿ.", "ಮೇ", "ಜೂನ್", "ಜುಲೈ", "ಆಗ.", "ಸೆಪ್ಟೆಂ.", "ಅಕ್ಟೋ.", "ನವೆಂ.", "ಡಿಸೆಂ."];

pub fn month(lang: Lang, m: u32) -> &'static str {
    let i = (m.clamp(1, 12) - 1) as usize;
    match lang {
        Lang::En => MONTHS_EN[i],
        Lang::Ta => MONTHS_TA[i],
        Lang::Kn => MONTHS_KN[i],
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
        (Lang::Kn, 0) => "ಇಂದು".into(),
        (Lang::Kn, 1) => "ನಿನ್ನೆ".into(),
        (Lang::Kn, d) if d < 0 => format!("{} ದಿನಗಳಲ್ಲಿ", -d),
        (Lang::Kn, d) => format!("{d} ದಿನಗಳ ಹಿಂದೆ"),
    }
}

/// Meeting topics are stored in English so the data stays consistent; shown translated.
pub fn topic_label(lang: Lang, topic: &str) -> String {
    if lang == Lang::Kn {
        return match topic {
            "Crop advisory" => "ಬೆಳೆ ಸಲಹೆ",
            "Input supply" => "ಒಳಸುರಿ ಪೂರೈಕೆ",
            "Market linkage" => "ಮಾರುಕಟ್ಟೆ ಸಂಪರ್ಕ",
            "Training" => "ತರಬೇತಿ",
            "Share collection" => "ಷೇರು ಹಣ ಸಂಗ್ರಹ",
            "General" => "ಸಾಮಾನ್ಯ",
            other => other,
        }
        .to_string();
    }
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
    if lang == Lang::Kn {
        return match c {
            "Marginal Farmer" => "ಅತಿ ಸಣ್ಣ ರೈತ",
            "Small Farmer" => "ಸಣ್ಣ ರೈತ",
            "Big Farmer" => "ದೊಡ್ಡ ರೈತ",
            "Landless Farmer" => "ಭೂರಹಿತ ರೈತ",
            other => other,
        }
        .to_string();
    }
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

#[cfg(test)]
mod tests {
    use super::Lang;
    #[test]
    fn local_language() {
        assert_eq!(Lang::local_for("NABARD-2"), Lang::Kn);
        assert_eq!(Lang::local_for("NABARD-1"), Lang::Ta);
        assert_eq!(Lang::local_for("SFAC-3"), Lang::Ta);
    }
}
