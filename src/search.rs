//! Farmer directory and forgiving search (name, father, village, FIG, mobile, folio).
use std::collections::HashMap;
use std::sync::Arc;

use crate::model::{nat_cmp, short_fig, Farmer};

#[derive(Debug, PartialEq)]
pub struct Idx {
    pub f: Farmer,
    n: String,
    hay: String,
    sk: String,
    ph: String,
    idl: String,
}

impl Idx {
    pub fn new(f: Farmer) -> Self {
        let n = norm(&f.name);
        let hay = norm(&format!("{} {} {} {}", f.name, f.father, f.village, short_fig(&f.fig)));
        let sk = skel(&format!("{} {}", f.name, f.father));
        let ph = f.phones.join(" ");
        let idl = f.id.to_lowercase();
        Idx { f, n, hay, sk, ph, idl }
    }
}

/// Lowercase ASCII words separated by single spaces.
pub fn norm(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut space = true;
    for c in s.chars().flat_map(char::to_lowercase) {
        if c.is_ascii_alphanumeric() {
            out.push(c);
            space = false;
        } else if !space {
            out.push(' ');
            space = true;
        }
    }
    out.trim_end().to_string()
}

/// Consonant skeleton, tolerant of transliteration differences:
/// Murugesan / Murugeshan, Palanisamy / Palaniswamy, Senthil / Sendhil (partly).
pub fn skel(s: &str) -> String {
    let mut out = String::new();
    let mut prev = None;
    for c in norm(s).chars() {
        if "aeiouyhw".contains(c) || Some(c) == prev {
            continue;
        }
        out.push(c);
        prev = Some(c);
    }
    out
}

/// Search index for a roster (built once per download).
pub fn index(roster: &[Farmer]) -> Vec<Arc<Idx>> {
    roster.iter().cloned().map(|f| Arc::new(Idx::new(f))).collect()
}

#[derive(Debug, PartialEq, Default)]
pub struct Directory {
    pub all: Vec<Arc<Idx>>,
    pub by_id: HashMap<String, Arc<Idx>>,
    members: HashMap<String, Vec<Arc<Idx>>>,
    /// FIG names in natural order ("FIG 2" before "FIG 10"); farmers without a FIG are left out.
    pub figs: Vec<String>,
    pub villages: Vec<String>,
}

impl Directory {
    pub fn build(base: &[Arc<Idx>], extra: &[Farmer]) -> Self {
        let mut all: Vec<Arc<Idx>> = base.to_vec();
        all.extend(extra.iter().cloned().map(|f| Arc::new(Idx::new(f))));
        let by_id = all.iter().map(|x| (x.f.id.clone(), x.clone())).collect();
        let mut members: HashMap<String, Vec<Arc<Idx>>> = HashMap::new();
        for x in &all {
            members.entry(x.f.fig.clone()).or_default().push(x.clone());
        }
        for v in members.values_mut() {
            v.sort_by_key(|x| x.f.name.to_lowercase());
        }
        let mut figs: Vec<String> = members.keys().filter(|g| !g.trim().is_empty()).cloned().collect();
        figs.sort_by(|a, b| nat_cmp(a, b));
        let mut villages: Vec<String> = all.iter().map(|x| x.f.village.clone()).filter(|v| !v.is_empty()).collect();
        villages.sort();
        villages.dedup();
        Directory { all, by_id, members, figs, villages }
    }

    pub fn members(&self, fig: &str) -> &[Arc<Idx>] {
        self.members.get(fig).map(Vec::as_slice).unwrap_or(&[])
    }

    pub fn name(&self, id: &str) -> String {
        self.by_id.get(id).map(|x| x.f.name.clone()).unwrap_or_default()
    }
}

pub fn search(all: &[Arc<Idx>], q: &str, limit: usize) -> Vec<Arc<Idx>> {
    let raw = q.trim();
    if raw.is_empty() {
        return vec![];
    }
    let mut out: Vec<(i32, &Arc<Idx>)> = vec![];
    if raw.chars().all(|c| c.is_ascii_digit() || " +-".contains(c)) {
        let digits: String = raw.chars().filter(char::is_ascii_digit).collect();
        if digits.len() < 3 {
            return vec![];
        }
        for x in all {
            if x.ph.contains(&digits) {
                out.push((if x.f.phones.iter().any(|p| p.ends_with(&digits)) { 0 } else { 1 }, x));
            }
        }
    } else {
        let compact: String = raw.to_lowercase().chars().filter(|c| !c.is_whitespace()).collect();
        let letters = compact.trim_end_matches(|c: char| c.is_ascii_digit());
        let is_folio = !letters.is_empty() && letters.len() < compact.len() && letters.chars().all(|c| c.is_ascii_alphabetic());
        let qn = norm(raw);
        let toks: Vec<&str> = qn.split(' ').filter(|t| !t.is_empty()).collect();
        if toks.is_empty() {
            return vec![];
        }
        let first = format!(" {}", toks[0]);
        let skels: Vec<String> = toks.iter().map(|t| skel(t)).collect();
        'farmer: for x in all {
            if is_folio && x.idl == compact {
                out.push((-2, x));
                continue;
            }
            if is_folio && x.idl.starts_with(&compact) {
                out.push((-1, x));
                continue;
            }
            let mut fuzzy = false;
            for (t, st) in toks.iter().zip(&skels) {
                if x.hay.contains(t) {
                    continue;
                }
                if st.len() >= 2 && x.sk.contains(st.as_str()) {
                    fuzzy = true;
                    continue;
                }
                continue 'farmer;
            }
            let mut score = if x.n.starts_with(&qn) {
                0
            } else if format!(" {}", x.n).contains(&first) {
                1
            } else {
                2
            };
            if fuzzy {
                score += 3;
            }
            out.push((score, x));
        }
    }
    out.sort_by(|a, b| a.0.cmp(&b.0).then_with(|| a.1.f.name.cmp(&b.1.f.name)));
    out.into_iter().take(limit).map(|(_, x)| x.clone()).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn f(id: &str, name: &str, phone: &str) -> Farmer {
        Farmer { id: id.into(), name: name.into(), phones: vec![phone.into()], fig: "X FIG".into(), ..Default::default() }
    }

    #[test]
    fn finds_by_name_phone_folio_and_spelling() {
        let all: Vec<Arc<Idx>> = [f("M1", "Murugesan.K", "9876543210"), f("S12", "Selvi", "9123456789"), f("S120", "Senthil", "9000000001")]
            .into_iter()
            .map(|x| Arc::new(Idx::new(x)))
            .collect();
        assert_eq!(search(&all, "muru", 5)[0].f.id, "M1");
        assert_eq!(search(&all, "Murugeshan", 5)[0].f.id, "M1");
        assert_eq!(search(&all, "3210", 5)[0].f.id, "M1");
        let r = search(&all, "s12", 5);
        assert_eq!(r[0].f.id, "S12");
        assert_eq!(r.len(), 2);
    }
}
