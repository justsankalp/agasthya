//! Data model. The same JSON shapes are stored on the phone and in the private data repository.
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use crate::i18n::Lang;
use crate::util::slug;

fn is_false(b: &bool) -> bool {
    !*b
}
fn is_zero(n: &u32) -> bool {
    *n == 0
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, Default)]
pub struct Farmer {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub father: String,
    #[serde(default)]
    pub phones: Vec<String>,
    #[serde(default)]
    pub age: Option<u32>,
    #[serde(default)]
    pub gender: String,
    #[serde(default)]
    pub village: String,
    #[serde(default)]
    pub panchayat: String,
    pub fig: String,
    #[serde(default)]
    pub joined: Option<String>,
    #[serde(default)]
    pub acres: Option<f64>,
    #[serde(default)]
    pub category: String,
    /// Registered through the app (not in the original master sheet).
    #[serde(default, skip_serializing_if = "is_false")]
    pub is_new: bool,
    /// Only on this phone so far; folio not assigned yet. Never written to the repo.
    #[serde(default, skip_serializing_if = "is_false")]
    pub pending: bool,
    /// The temporary id used before the folio was assigned.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tmp_id: Option<String>,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub added_by: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub added_in: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub created_at: String,
}

impl Farmer {
    /// Folio prefix: first letter of the farmer's name.
    /// Folio as written in the register. Ids like "G27#2" mark a folio repeated in the master sheet; "#12" a blank one.
    pub fn folio(&self) -> &str {
        self.id.split('#').next().unwrap_or("")
    }

    pub fn folio_letter(&self) -> char {
        self.name.chars().find(|c| c.is_ascii_alphabetic()).map(|c| c.to_ascii_uppercase()).unwrap_or('X')
    }
}

/// Next folio for a letter: letter + (how many folios already use that letter) + 1.
/// Uses the highest existing number so a gap can never cause a duplicate.
pub fn next_folio<'a>(letter: char, existing: impl Iterator<Item = &'a str>) -> String {
    let mut count = 0u32;
    let mut max = 0u32;
    for id in existing {
        let mut cs = id.chars();
        if cs.next() == Some(letter) {
            if let Ok(n) = cs.as_str().parse::<u32>() {
                count += 1;
                max = max.max(n);
            }
        }
    }
    format!("{}{}", letter, count.max(max) + 1)
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, Default)]
pub struct Att {
    pub present: bool,
    pub at: String,
    #[serde(default)]
    pub by: String,
}

/// One follow-up task agreed at a meeting.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, Default)]
pub struct ActionItem {
    pub id: String,
    pub text: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub who: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub due: String,
    #[serde(default, skip_serializing_if = "is_false")]
    pub done: bool,
    #[serde(default, skip_serializing_if = "is_false")]
    pub deleted: bool,
    /// Last change; the newest copy wins when two phones edit the same item.
    pub at: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub by: String,
}

/// Minutes of meeting.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, Default)]
pub struct Minutes {
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub discussion: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub decisions: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub next_date: String,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub actions: Vec<ActionItem>,
    /// Last edit of the text fields above.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub at: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub by: String,
}

impl Minutes {
    pub fn is_empty(&self) -> bool {
        self.discussion.is_empty() && self.decisions.is_empty() && self.next_date.is_empty() && self.actions.is_empty()
    }
    /// Anything worth showing (deleted action items don't count).
    pub fn has_content(&self) -> bool {
        !self.discussion.trim().is_empty() || !self.decisions.trim().is_empty() || !self.next_date.is_empty() || self.live_actions().next().is_some()
    }
    pub fn live_actions(&self) -> impl Iterator<Item = &ActionItem> {
        self.actions.iter().filter(|a| !a.deleted)
    }
}

/// Text fields: newest edit wins. Action items: merged one by one, newest change wins.
pub fn merge_minutes(a: &Minutes, b: &Minutes) -> Minutes {
    let mut out = if b.at > a.at { b.clone() } else { a.clone() };
    let mut actions = a.actions.clone();
    for x in &b.actions {
        match actions.iter_mut().find(|y| y.id == x.id) {
            Some(y) if y.at >= x.at => {}
            Some(y) => *y = x.clone(),
            None => actions.push(x.clone()),
        }
    }
    out.actions = actions;
    out
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, Default)]
pub struct Meeting {
    pub id: String,
    pub fig: String,
    pub date: String,
    #[serde(default)]
    pub topic: String,
    pub created_at: String,
    #[serde(default)]
    pub created_by: String,
    #[serde(default)]
    pub updated_at: String,
    #[serde(default, skip_serializing_if = "is_false")]
    pub deleted: bool,
    /// farmer id -> latest mark. Unmarking keeps the entry with present = false so sync can merge.
    #[serde(default)]
    pub attendees: BTreeMap<String, Att>,
    #[serde(default, skip_serializing_if = "Minutes::is_empty")]
    pub minutes: Minutes,
    /// Local only: changed on this phone since the last successful upload.
    #[serde(default, skip_serializing_if = "is_false")]
    pub dirty: bool,
    #[serde(default, skip_serializing_if = "is_zero")]
    pub rev: u32,
}

impl Meeting {
    pub fn is_present(&self, fid: &str) -> bool {
        self.attendees.get(fid).is_some_and(|a| a.present)
    }
    pub fn count(&self) -> usize {
        self.attendees.values().filter(|a| a.present).count()
    }
    pub fn present_ids(&self) -> impl Iterator<Item = &String> {
        self.attendees.iter().filter(|(_, a)| a.present).map(|(k, _)| k)
    }
    /// Where this meeting lives in the data repository.
    pub fn path(&self, fpo: &str) -> String {
        format!("{}{}_{}_{}.json", meetings_dir(fpo), self.date, slug(self.fig.trim_end_matches(" FIG")), self.id)
    }
    /// Copy without local-only fields, as stored in the repo.
    pub fn clean(&self) -> Meeting {
        Meeting { dirty: false, rev: 0, ..self.clone() }
    }
    pub fn has_pending_farmers(&self) -> bool {
        self.attendees.keys().any(|k| k.starts_with("tmp-"))
    }
}

/// Merge two copies of the same meeting: newest mark per farmer wins; details follow the newest edit.
pub fn merge(a: &Meeting, b: &Meeting) -> Meeting {
    let mut out = if b.updated_at > a.updated_at { b.clone() } else { a.clone() };
    out.attendees = a.attendees.clone();
    for (k, v) in &b.attendees {
        match out.attendees.get(k) {
            Some(cur) if cur.at >= v.at => {}
            _ => {
                out.attendees.insert(k.clone(), v.clone());
            }
        }
    }
    out.minutes = merge_minutes(&a.minutes, &b.minutes);
    out.deleted = a.deleted || b.deleted;
    out.dirty = a.dirty;
    out.rev = a.rev;
    out
}

/* ---------- where things live in the private data repository ---------- */

pub const INDEX_PATH: &str = "fpos.json";
/// Written by the coordinator to clear all meetings: phones drop every meeting created before `at`
/// and never upload those again. Farmers and rosters are not affected.
pub const RESET_PATH: &str = "reset.json";

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Reset {
    pub at: String,
}

/// Meetings still valid after a reset at `reset` (ISO time).
pub fn after_reset(reset: Option<&str>, m: &Meeting) -> bool {
    reset.is_none_or(|r| m.created_at.as_str() >= r)
}

pub fn fpo_dir(fpo: &str) -> String {
    format!("fpos/{fpo}/")
}
pub fn roster_path(fpo: &str) -> String {
    format!("fpos/{fpo}/roster.json")
}
pub fn new_farmers_path(fpo: &str) -> String {
    format!("fpos/{fpo}/new_farmers.json")
}
pub fn meetings_dir(fpo: &str) -> String {
    format!("fpos/{fpo}/meetings/")
}

/// One FPO in the index (`fpos.json`).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, Default)]
pub struct FpoInfo {
    pub id: String,
    pub cluster: String,
    pub name: String,
    #[serde(default)]
    pub farmers: u32,
    #[serde(default)]
    pub figs: u32,
    #[serde(default)]
    pub villages: u32,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Settings {
    pub organizer: String,
    pub token: String,
    pub repo: String,
    pub lang: Lang,
    /// The FPO this phone works with (id from the index).
    #[serde(default)]
    pub fpo: String,
    /// The organizer picked the FPO themselves. A setup link or the move from the Sulur-only
    /// version only suggests one, so the FPO list is still shown once.
    #[serde(default)]
    pub fpo_chosen: bool,
    /// Set up from an organizer's setup link: this phone works with that one FPO only and cannot
    /// switch (the coordinator's own phone, set up without a link, can).
    #[serde(default)]
    pub fpo_locked: bool,
}

pub const DEFAULT_REPO: &str = "justsankalp/fpo-fig-data";

impl Default for Settings {
    fn default() -> Self {
        Settings { organizer: String::new(), token: String::new(), repo: DEFAULT_REPO.into(), lang: Lang::En, fpo: String::new(), fpo_chosen: false, fpo_locked: false }
    }
}

pub const TOPICS: [&str; 6] = ["Crop advisory", "Input supply", "Market linkage", "Training", "Share collection", "General"];

pub fn short_fig(g: &str) -> &str {
    g.strip_suffix(" FIG").unwrap_or(g)
}

/// Order "FIG 2" before "FIG 10".
pub fn nat_cmp(a: &str, b: &str) -> std::cmp::Ordering {
    fn chunks(s: &str) -> Vec<(bool, String)> {
        let mut out: Vec<(bool, String)> = vec![];
        for c in s.to_lowercase().chars() {
            let d = c.is_ascii_digit();
            match out.last_mut() {
                Some((kind, buf)) if *kind == d => buf.push(c),
                _ => out.push((d, c.to_string())),
            }
        }
        out
    }
    let (ca, cb) = (chunks(a), chunks(b));
    for (x, y) in ca.iter().zip(&cb) {
        let o = if x.0 && y.0 {
            let (nx, ny) = (x.1.trim_start_matches('0'), y.1.trim_start_matches('0'));
            nx.len().cmp(&ny.len()).then_with(|| nx.cmp(ny))
        } else {
            x.1.cmp(&y.1)
        };
        if o != std::cmp::Ordering::Equal {
            return o;
        }
    }
    ca.len().cmp(&cb.len())
}

/// Setup links carry the access key and the FPO scrambled (`#join=…`), so the key is not visible
/// in the link and can't simply be copied out of it. This is not encryption: it only keeps the
/// key out of sight of organizers, whose phones are locked to their FPO.
const INVITE_MASK: &[u8] = b"agasthya-fig-meetings";

fn mask(bytes: &mut [u8]) {
    for (i, b) in bytes.iter_mut().enumerate() {
        *b ^= INVITE_MASK[i % INVITE_MASK.len()].wrapping_add((i / INVITE_MASK.len()) as u8);
    }
}

/// The FPO value of a master organizer's (coordinator's) setup link: all FPOs, no lock.
pub const ALL_FPOS: &str = "*";

pub fn encode_invite(token: &str, fpo: &str) -> String {
    use base64::{engine::general_purpose::URL_SAFE_NO_PAD, Engine};
    let mut b = format!("{fpo}\n{token}").into_bytes();
    mask(&mut b);
    URL_SAFE_NO_PAD.encode(b)
}

/// (access key, FPO id)
pub fn decode_invite(s: &str) -> Option<(String, String)> {
    use base64::{engine::general_purpose::URL_SAFE_NO_PAD, Engine};
    let mut b = URL_SAFE_NO_PAD.decode(s.trim()).ok()?;
    mask(&mut b);
    let text = String::from_utf8(b).ok()?;
    let (fpo, token) = text.split_once('\n')?;
    (!token.trim().is_empty() && !fpo.is_empty()).then(|| (token.trim().to_string(), fpo.to_string()))
}

#[cfg(test)]
mod tests {
    #[test]
    fn invite_round_trip_hides_key() {
        let tok = "github_pat_11ABCDEFG0123456789_abcdefghijklmnopqrstuvwxyz";
        let s = super::encode_invite(tok, "nabard-2-madikeri");
        assert!(!s.contains("github") && !s.contains("madikeri") && !s.contains("pat_"));
        assert!(s.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_'));
        assert_eq!(super::decode_invite(&s), Some((tok.to_string(), "nabard-2-madikeri".to_string())));
        assert_eq!(super::decode_invite("garbage!"), None);
        let m = |c: &str| super::Meeting { created_at: c.into(), ..Default::default() };
        assert!(super::after_reset(None, &m("2026-12-01T00:00:00.000Z")));
        assert!(!super::after_reset(Some("2026-12-19T10:00:00.000Z"), &m("2026-12-09T08:00:00.000Z")));
        assert!(super::after_reset(Some("2026-12-19T10:00:00.000Z"), &m("2026-12-19T10:05:00.000Z")));
        let all = super::encode_invite(tok, super::ALL_FPOS);
        assert_eq!(super::decode_invite(&all).map(|v| v.1), Some("*".to_string()));
    }

    use super::*;

    #[test]
    fn folio_rule() {
        let ids = ["S1", "S2", "S3", "A1", "SA9"];
        assert_eq!(next_folio('S', ids.iter().copied()), "S4");
        assert_eq!(next_folio('B', ids.iter().copied()), "B1");
        // a gap never produces a duplicate
        assert_eq!(next_folio('K', ["K1", "K5"].iter().copied()), "K6");
    }

    #[test]
    fn merge_latest_wins() {
        let mut a = Meeting { id: "m".into(), ..Default::default() };
        let mut b = a.clone();
        a.attendees.insert("S1".into(), Att { present: true, at: "2026-01-01T10:00:00Z".into(), by: "x".into() });
        b.attendees.insert("S1".into(), Att { present: false, at: "2026-01-01T10:05:00Z".into(), by: "y".into() });
        b.attendees.insert("K2".into(), Att { present: true, at: "2026-01-01T10:01:00Z".into(), by: "y".into() });
        let m = merge(&a, &b);
        assert!(!m.is_present("S1"));
        assert!(m.is_present("K2"));
        assert_eq!(merge(&b, &a), Meeting { dirty: false, ..m.clone() });
    }

    #[test]
    fn minutes_merge_text_newest_and_actions_by_item() {
        let item = |id: &str, text: &str, done: bool, at: &str| ActionItem { id: id.into(), text: text.into(), done, at: at.into(), ..Default::default() };
        let a = Minutes { discussion: "old".into(), at: "2026-01-01T10:00:00Z".into(), actions: vec![item("1", "Buy seeds", false, "2026-01-01T10:00:00Z")], ..Default::default() };
        let b = Minutes {
            discussion: "new".into(),
            at: "2026-01-01T11:00:00Z".into(),
            actions: vec![item("1", "Buy seeds", true, "2026-01-01T12:00:00Z"), item("2", "Soil test", false, "2026-01-01T11:00:00Z")],
            ..Default::default()
        };
        let mut c = a.clone();
        c.actions.push(item("3", "Call bank", false, "2026-01-01T10:30:00Z"));
        let m = merge_minutes(&c, &b);
        assert_eq!(m.discussion, "new");
        assert_eq!(m.actions.len(), 3);
        assert!(m.actions.iter().find(|x| x.id == "1").unwrap().done);
        assert!(Minutes::default().is_empty());
        let json = serde_json::to_string(&Meeting::default()).unwrap();
        assert!(!json.contains("minutes"), "empty minutes are not written");
    }

    #[test]
    fn natural_order_and_folio() {
        let mut v = vec!["FIG 10", "FIG 2", "Annur FIG", "FIG 1"];
        v.sort_by(|a, b| nat_cmp(a, b));
        assert_eq!(v, ["Annur FIG", "FIG 1", "FIG 2", "FIG 10"]);
        let f = Farmer { id: "G27#2".into(), ..Default::default() };
        assert_eq!(f.folio(), "G27");
        assert_eq!(Farmer { id: "#12".into(), ..Default::default() }.folio(), "");
    }
}
