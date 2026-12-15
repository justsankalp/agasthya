"""Extract every FPO's farmer roster from the master workbooks into the PRIVATE data repo.

    uv run --with openpyxl python scripts/extract_fpos.py <folder with the .xlsx files> <data repo checkout>

Writes  <data repo>/fpos.json                (index: cluster, FPO, counts)
        <data repo>/fpos/<fpo-id>/roster.json (one farmer per line)

Privacy rules
- Only allow-listed columns are ever read. Identity-document columns (Aadhaar, PAN) are never
  touched: a header that looks like one can never be mapped, and the script stops if one is.
- This script is public; its OUTPUT is not. Never write the output into the app repository.
"""
import collections
import datetime as dt
import json
import re
import sys
from pathlib import Path

import openpyxl

FORBIDDEN = re.compile(r"aadh|adhar|\bpan\b|pan\s*(no|number|card)", re.I)

# normalised header -> field. Anything not listed here is never read.
ALLOWED = {
    "farmer name": "name",
    "father name": "father",
    "father name/husband name": "father",
    "contact number": "phones",
    "date of birth": "dob",
    "age": "age",
    "gender": "gender",
    "village": "village",
    "panchayat name": "panchayat",
    "fig": "fig",
    "fig name": "fig_name",
    "fig number": "fig_no",
    "fig no": "fig_no",
    "date of joining in fpo": "joined",
    "area of land-acres": "acres",
    "landholding": "acres",
    "farming category": "category",
    "folio no": "folio",
    "folio no.": "folio",
    "folio number": "folio",
}
# the "FIG Names" sheet (NABARD-1 workbook): FIG number -> FIG name per FPO
FIG_NAMES_SHEET = "fig names"
FIG_NAMES_ALLOWED = {"location": "loc", "fig no": "no", "fig name": "name"}
assert not any(FORBIDDEN.search(h) for h in ALLOWED), "identity columns must never be extracted"

CLUSTERS = [  # (file name pattern, cluster label)
    (re.compile(r"nabard\s*-?\s*1\b|^0?2\s*farmer\s*master", re.I), "NABARD-1"),  # "02 FARMER MASTER.xlsx"
    (re.compile(r"nabard\s*-?\s*2", re.I), "NABARD-2"),
    (re.compile(r"sfac\s*-?\s*1", re.I), "SFAC-1"),
    (re.compile(r"sfac\s*-?\s*2", re.I), "SFAC-2"),
    (re.compile(r"sfac\s*-?\s*3", re.I), "SFAC-3"),
]
# Workbooks whose sheets are not one-per-FPO: sheet title -> FPO name; every other sheet is skipped.
# NABARD-1: "Kadayampatty" is a partial copy (302 rows, no FIGs) of "Kadayampatty Farmer Master", and
# "Sheet21" repeats "Sultanpet" (749 of its 750 rows are identical; Sultanpet has 777).
SHEETS = {
    "NABARD-1": {"Mecheri": "Mecheri", "Kadayampatty Farmer Master": "Kadayampatty", "Marakkanam": "Marakkanam", "Sultanpet": "Sultanpet"},
}
TODAY = dt.date.today()


def clean(v):
    return re.sub(r"\s+", " ", str(v)).strip() if v is not None else ""


def norm_header(h):
    return clean(h).lower()


def slug(s):
    return re.sub(r"[^a-z0-9]+", "-", s.lower()).strip("-")


def nice(s):
    """Title-case shouting text, keep FIG upper-case."""
    s = clean(s)
    if s.isupper() or s.islower():
        s = s.title()
    return re.sub(r"\bfig\b", "FIG", s, flags=re.I)


def phones(v):
    if v is None:
        return []
    found = re.findall(r"\d{10,12}", re.sub(r"[ \t\-]", "", str(v)))
    return list(dict.fromkeys(p[-10:] for p in found))


def parse_date(v):
    if isinstance(v, dt.datetime):
        return v.date()
    if isinstance(v, dt.date):
        return v
    s = clean(v)
    for fmt in ("%d-%m-%Y", "%d/%m/%Y", "%d.%m.%Y", "%Y-%m-%d", "%d-%m-%y", "%d/%m/%y", "%d.%m.%y"):
        try:
            return dt.datetime.strptime(s, fmt).date()
        except ValueError:
            pass
    return None


def age_of(dob, age_cell):
    d = parse_date(dob)
    if d and 1920 < d.year < TODAY.year - 15:
        return TODAY.year - d.year - ((TODAY.month, TODAY.day) < (d.month, d.day))
    if isinstance(age_cell, (int, float)) and 15 < age_cell < 110:
        return int(age_cell)
    s = clean(age_cell)
    return int(s) if s.isdigit() and 15 < int(s) < 110 else None


NUM_ONLY = re.compile(r"^\s*(?:fig)?\s*(?:no\.?)?\s*[-#.]?\s*0*(\d{1,3})\s*(?:fig)?\s*$", re.I)  # "FIG 7", "07", "39FIG"
TRAILING = re.compile(r"^(.*?)\s*-?\s*\(?\s*fig\s*-?\s*0*(\d{1,3})\s*\)?\s*$", re.I)


def fig_number(v):
    if isinstance(v, (int, float)):
        return int(v)
    m = NUM_ONLY.match(clean(v))
    return int(m.group(1)) if m else None


def fig_name(s):
    s = clean(s)
    if not s:
        return ""
    s = nice(s)
    if not re.search(r"\bFIG\b", s):
        s = re.sub(r"fig$", "", s, flags=re.I).strip() + " FIG"
    return s


def numbers_are_per_village(rows):
    """True when FIG names end in numbers that restart per village ("Gonur FIG 1", "Banapuram FIG 1"):
    one number used under several different names. Then the number is part of the name, not the
    FPO's FIG number."""
    names_for = collections.defaultdict(collections.Counter)
    for r in rows:
        raw = r.get("fig") if fig_number(r.get("fig")) is None else ""
        name = clean(r.get("fig_name")) or clean(raw)
        m = TRAILING.match(name) if name else None
        if m and m.group(1).strip():
            names_for[int(m.group(2))][clean(m.group(1)).lower()] += 1
    return any(sum(1 for c in names.values() if c >= 3) >= 2 for names in names_for.values())


def resolve_figs(rows):
    """rows: list of dicts with raw 'fig', 'fig_name', 'fig_no'. Returns one FIG label per row."""
    has_no_col = any(r.get("fig_no") not in (None, "") for r in rows)
    local = numbers_are_per_village(rows)
    pairs = []  # (number or None, name or "")
    for r in rows:
        raw, name, no = r.get("fig"), clean(r.get("fig_name")), r.get("fig_no")
        n = fig_number(no) if no not in (None, "") else None
        if raw not in (None, ""):
            rn = fig_number(raw)
            if rn is not None:  # the 'FIG' column holds the number
                n = n if n is not None else rn
            elif not name:
                name = clean(raw)
        if n is None and name and not has_no_col:
            m = TRAILING.match(name)  # "Annadatha FIG 14", "... - (FIG 8)"
            if m and not re.fullmatch(r"\s*", m.group(1)):
                if local:  # "Gonur FIG - 1", "Gonur FIG -1" -> "Gonur FIG 1": the number is part of the name
                    name = f"{nice(m.group(1))} FIG {int(m.group(2))}"
                else:
                    name, n = m.group(1), int(m.group(2))
        pairs.append((n, fig_name(name)))

    numbered = sum(1 for n, _ in pairs if n is not None)
    if numbered == 0:
        return [name for _, name in pairs]

    # number -> most common name; name -> number when unambiguous
    names_for = collections.defaultdict(collections.Counter)
    nums_for = collections.defaultdict(set)
    for n, name in pairs:
        if n is not None and name:
            names_for[n][name] += 1
            nums_for[name].add(n)
    label = {}
    size = collections.Counter(n for n, _ in pairs if n is not None)
    for n in {n for n, _ in pairs if n is not None}:
        best, votes = names_for[n].most_common(1)[0] if names_for[n] else ("", 0)
        # a name written on only one or two of a FIG's rows is more likely a stray than its name
        if votes < 3 and votes * 4 < size[n]:
            best = ""
        label[n] = best or f"FIG {n}"
    # two numbers sharing one name: keep them apart
    seen = collections.Counter(label.values())
    for n, lab in label.items():
        if seen[lab] > 1 and lab != f"FIG {n}":
            label[n] = f"{lab} ({n})"
    out = []
    for n, name in pairs:
        if n is not None:
            out.append(label[n])
        elif name and len(nums_for.get(name, ())) == 1:
            out.append(label[next(iter(nums_for[name]))])
        else:
            out.append(name)
    return out


def find_header(rows):
    """The header is the first row (of the first five) with a 'Farmer Name' cell; rows above it are titles."""
    for _ in range(5):
        r = next(rows, None)
        if r is None:
            return None
        h = [norm_header(c) for c in r]
        if "farmer name" in h:
            return h
    return None


def read_fig_names(wb):
    """FPO (lower-case) -> {FIG number: FIG name}, from the FIG Names sheet if there is one."""
    ws = next((w for w in wb.worksheets if norm_header(w.title) == FIG_NAMES_SHEET), None)
    if ws is None:
        return {}
    rows = ws.iter_rows(values_only=True)
    header = find_header(rows) or []
    col = {}
    for i, h in enumerate(header):
        if not FORBIDDEN.search(h) and h in FIG_NAMES_ALLOWED and FIG_NAMES_ALLOWED[h] not in col:
            col[FIG_NAMES_ALLOWED[h]] = i
    if len(col) < 3:
        return {}
    votes = collections.defaultdict(lambda: collections.defaultdict(collections.Counter))
    for r in rows:
        loc, no, name = (r[col[k]] if col[k] < len(r) else None for k in ("loc", "no", "name"))
        n = fig_number(no)
        if clean(loc) and n is not None and clean(name):
            votes[clean(loc).lower()][n][fig_name(name)] += 1
    return {loc: {n: c.most_common(1)[0][0] for n, c in per.items()} for loc, per in votes.items()}


def read_sheet(ws):
    rows = ws.iter_rows(values_only=True)
    header = find_header(rows)
    if header is None:
        raise SystemExit(f"{ws.title}: no 'Farmer Name' column")
    col = {}
    for i, h in enumerate(header):
        if FORBIDDEN.search(h):
            continue  # never mapped, never read
        f = ALLOWED.get(h)
        if f and f not in col:  # first occurrence wins (duplicate headers exist)
            col[f] = i
    assert all(not FORBIDDEN.search(header[i]) for i in col.values())
    if "name" not in col:
        raise SystemExit(f"{ws.title}: no 'Farmer Name' column")

    raw = []
    for r in rows:
        get = lambda k: r[col[k]] if k in col and col[k] < len(r) else None  # noqa: E731 - only allow-listed indices
        if not clean(get("name")):
            continue
        raw.append({k: get(k) for k in col})
    return raw


def name_numbered_figs(figs, names):
    """'FIG 7' -> the FIG's name from the FIG Names sheet, keeping names unique."""
    if not names:
        return figs
    taken = collections.Counter(names.values())
    out = []
    for g in figs:
        m = re.fullmatch(r"FIG (\d+)", g)
        if m and int(m.group(1)) in names:
            n = int(m.group(1))
            g = names[n] if taken[names[n]] == 1 else f"{names[n]} ({n})"
        out.append(g)
    return out


def build_fpo(raw, fig_names=None):
    figs = name_numbered_figs(resolve_figs(raw), fig_names or {})
    farmers, seen = [], collections.Counter()
    for i, (r, fig) in enumerate(zip(raw, figs), start=1):
        folio = re.sub(r"\s+", "", clean(r.get("folio"))).upper()
        if folio:
            seen[folio] += 1
            fid = folio if seen[folio] == 1 else f"{folio}#{seen[folio]}"
        else:
            fid = f"#{i}"
        name = clean(r.get("name"))
        joined = parse_date(r.get("joined"))
        acres = r.get("acres")
        try:
            acres = round(float(acres), 2) if acres not in (None, "") else None
        except (TypeError, ValueError):
            acres = None
        cats = clean(r.get("category"))
        farmers.append({
            "id": fid,
            "name": nice(name) if (name.isupper() or name.islower()) else name,
            "father": nice(r.get("father")),
            "phones": phones(r.get("phones")),
            "age": age_of(r.get("dob"), r.get("age")),
            "gender": "F" if clean(r.get("gender")).upper().startswith(("F", "W")) else "M",
            "village": nice(r.get("village")),
            "panchayat": nice(r.get("panchayat")),
            "fig": fig,
            "joined": joined.isoformat() if joined and 2000 < joined.year <= TODAY.year else None,
            "acres": acres,
            "category": cats.title() if cats else "",
        })
    return farmers


def write_roster(path, farmers):
    path.parent.mkdir(parents=True, exist_ok=True)
    lines = ",\n".join(json.dumps(f, ensure_ascii=False, separators=(",", ":")) for f in farmers)
    path.write_text("[\n" + lines + "\n]\n", encoding="utf-8")


def main():
    src, out = Path(sys.argv[1]), Path(sys.argv[2])
    index = []
    fingerprints = {}
    for f in sorted(src.glob("*.xlsx")):
        cluster = next((c for p, c in CLUSTERS if p.search(f.name)), None)
        if not cluster:
            print(f"skipping {f.name}: unknown cluster")
            continue
        wb = openpyxl.load_workbook(f, read_only=True)
        only = SHEETS.get(cluster)
        fig_names = read_fig_names(wb) if only else {}
        for ws in wb.worksheets:
            if only is not None and ws.title not in only:
                continue
            name = only[ws.title] if only else (clean(ws.title).title() if clean(ws.title).islower() else clean(ws.title))
            farmers = build_fpo(read_sheet(ws), fig_names.get(name.lower()))
            fid = f"{slug(cluster)}-{slug(name)}"
            write_roster(out / "fpos" / fid / "roster.json", farmers)
            figs = collections.Counter(x["fig"] for x in farmers)
            index.append({
                "id": fid,
                "cluster": cluster,
                "name": name,
                "farmers": len(farmers),
                "figs": len([g for g in figs if g]),
                "villages": len({x["village"] for x in farmers if x["village"]}),
            })
            fingerprints[fid] = {(x["name"], x["father"], x["village"]) for x in farmers}
            no_fig = figs.get("", 0)
            dup = sum(1 for x in farmers if "#" in x["id"])
            print(f"{fid:28} {len(farmers):5} farmers {index[-1]['figs']:3} FIGs {index[-1]['villages']:4} villages"
                  f"{f'  · {no_fig} without FIG' if no_fig else ''}{f'  · {dup} blank/duplicate folios' if dup else ''}")

    order = {c: i for i, (_, c) in enumerate(sorted(CLUSTERS, key=lambda x: x[1]))}
    index.sort(key=lambda x: (order[x["cluster"]], x["name"].lower()))
    (out / "fpos.json").write_text(json.dumps(index, ensure_ascii=False, indent=1) + "\n", encoding="utf-8")
    print(f"\n{len(index)} FPOs, {sum(x['farmers'] for x in index)} farmers -> {out}")

    ids = list(fingerprints)
    for i, a in enumerate(ids):
        for b in ids[i + 1:]:
            same = len(fingerprints[a] & fingerprints[b])
            if same > 50:
                print(f"note: {a} and {b} share {same} identical farmer records")


if __name__ == "__main__":
    main()
