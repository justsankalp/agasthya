# FIG meetings · attendance and minutes for FPOs

FIG organizers use this app on their phones to record Farmer Interest Group meetings: who attended, and the minutes of the meeting (what was discussed, decisions, action items, next meeting). It covers all 24 FPOs in the NABARD-1, NABARD-2, SFAC-1, SFAC-2 and SFAC-3 clusters. It works offline at meetings and syncs whenever the phone is online. The interface is in English plus the FPO's own language: **Kannada** for the NABARD-2 FPOs in Karnataka, and **Tamil** for the others (including NABARD-1).

**App:** https://sankalp.life/agasthya/
**Master view (read only, all FPOs):** https://sankalp.life/agasthya/master/

**This repository holds only the app's code, and no farmer data.** Farmer names, mobile numbers, villages, attendance and minutes are kept in a separate **private** repository. The app can read that repository only with an access key.

## For organizers

1. Open the setup link your coordinator sends and enter your name. If you don't have a link, open the app, enter your name and paste the access key yourself, then choose your FPO. In Chrome, use *Add to Home screen* so the app opens like any other app.
2. **Start a meeting:** pick the FIG and check the date (today by default).
3. **Attendance tab:** tap each member who is present. To add someone from another FIG, search by name, mobile number or folio no. To add a new farmer, tap *New farmer*. Until the phone syncs, they show as **"S – pending"**.
4. **Minutes tab:**
   - Fill in the topic, what was discussed and the decisions. The app saves as you type.
   - Add action items with who will do them and by when.
   - Set the date of the next meeting.
   - Use **Share** to send the minutes to the FIG's WhatsApp group, or **Print / PDF** to get a minutes page with an attendance register and a signature column.
5. You don't need internet at the meeting. The chip at the top shows the sync status.

Open action items from every meeting are listed on the dashboard and can be ticked off there.

## For master organizers

The **master view** shows every FPO at once: meetings, farmers reached, FIGs met and open action items per FPO, with each FPO's meetings, the FIGs that have not met yet, and each meeting's attendance and minutes. It cannot change anything. The coordinator sends the link from *Settings → Master view (read only)* in the app. For extra safety, give it its own access key with *Contents: read-only*.

## How the data is stored (private repository)

```
fpos.json                                    index: cluster, FPO, number of farmers, FIGs and villages
fpos/<fpo-id>/roster.json                    members from the master sheet
fpos/<fpo-id>/new_farmers.json               farmers registered through the app, with their folio numbers
fpos/<fpo-id>/meetings/<date>_<fig>_<id>.json   one file per meeting: attendance and minutes
```

- **Each phone works with one FPO.** It downloads only that FPO's list of about 750 farmers, and keeps its data separate from other FPOs. You can switch FPOs in *Settings*.
- **Folio numbers** follow the rule: the first letter of the name, plus 1 more than the number of folios in that FPO already using that letter (for example S152). A new farmer's folio is assigned when the phone syncs, never while offline, so two phones can never hand out the same number.
- **Conflicts:** every write includes the version of the file the phone last read. If another phone changed the file in the meantime, the app re-reads it and merges the two. The latest change wins, judged separately for each farmer's attendance, for the text of the minutes, and for each action item.
- **Aadhaar and PAN are never extracted** from the master sheets. Never commit the spreadsheets; `.gitignore` blocks `*.xlsx`.

## For the coordinator

### Making an access key

1. On GitHub, go to Settings → Developer settings → **Fine-grained personal access tokens** → *Generate new token*.
2. Under **Repository access**, choose *Only select repositories* and pick the private data repository (`fpo-fig-data`).
3. Under **Permissions**, set *Contents* to **Read and write**. Leave everything else as it is.
4. Set an expiry date and generate the token.
5. Paste it into the app on your own phone. Then use *Settings → Add another organizer → Share setup link* to send it to each organizer, one to one.
6. If a phone is lost, revoke the token on GitHub and send the other phones a new setup link.

### Updating the farmer lists

The extractor reads only allow-listed columns. Its output goes to the private repository, never to this one. Put all the master workbooks (NABARD-1 = `02 FARMER MASTER.xlsx`, NABARD-2, SFAC-1/2/3) in one folder; for workbooks with several sheets per FPO, `SHEETS` in the script says which sheet to use.

```sh
uv run --with openpyxl python scripts/extract_fpos.py ../fpos ../fpo-fig-data
cd ../fpo-fig-data && git add -A && git commit -m "Update rosters" && git push
```

## For developers

The app is written in Rust ([Leptos](https://leptos.dev) 0.8, client-side rendering) and compiled to WebAssembly with [Trunk](https://trunkrs.dev). A small service worker (`public/sw.js`) caches the app for offline use.

```sh
rustup target add wasm32-unknown-unknown
cargo install trunk          # or download a release binary
trunk serve --open           # dev server on http://127.0.0.1:8080
cargo test                   # folio rule, attendance and minutes merge, search
```

When code is pushed to `main`, `.github/workflows/pages.yml` builds the app and deploys it to GitHub Pages.

| File | Purpose |
|---|---|
| `src/model.rs` | Farmer, meeting and minutes types; folio rule; merge; data repository paths |
| `src/search.rs` | Search that tolerates spelling differences (Murugesan / Murugeshan) |
| `src/sync.rs` + `src/gh.rs` | Offline-first sync over the GitHub REST API (reads only the phone's FPO folder) |
| `src/state.rs` | App state, with each FPO's data stored separately on the phone; setup links |
| `src/views/` | Screens: setup, dashboard, meeting (attendance), minutes, farmers, settings, dialogs |
| `src/master/` + `master/` | The read-only master view (a second app, `src/bin/master.rs`, served at `…/master/`) |
| `src/i18n.rs` | Languages; Tamil/Kannada dates, topics and categories. UI text is inline, as `st.tx("English", "தமிழ்")` |
| `src/kn.rs` | Kannada text, keyed by the English string. `cargo test` fails if any UI text has no Kannada |
| `scripts/extract_fpos.py` | Master sheets → private data repository (allow-listed columns only) |
