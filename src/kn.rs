//! Kannada UI text, keyed by the English string used in `st.tx("English", "தமிழ்")`.
//! Anything missing here falls back to English, so a new screen never shows blank text.
//! Please have a Kannada-speaking coordinator review wording before wide rollout.

pub fn text(en: &str) -> Option<&'static str> {
    Some(match en {
        // farmers
        "No farmer found" => "ರೈತರು ಸಿಗಲಿಲ್ಲ",
        "Try part of the name, the last digits of the mobile number, or the folio no." => "ಹೆಸರಿನ ಒಂದು ಭಾಗ, ಮೊಬೈಲ್ ಸಂಖ್ಯೆಯ ಕೊನೆಯ ಅಂಕಿಗಳು ಅಥವಾ ಫೋಲಿಯೋ ಸಂಖ್ಯೆಯನ್ನು ಪ್ರಯತ್ನಿಸಿ.",
        "Farmers" => "ರೈತರು",
        "Search name, mobile no. or folio" => "ಹೆಸರು, ಮೊಬೈಲ್ ಸಂಖ್ಯೆ ಅಥವಾ ಫೋಲಿಯೋ",
        "Search farmers" => "ರೈತರನ್ನು ಹುಡುಕಿ",
        "All FIGs" => "ಎಲ್ಲಾ FIG",
        // dashboard
        "Meetings held" => "ನಡೆದ ಸಭೆಗಳು",
        "Attendance marked" => "ದಾಖಲಾದ ಹಾಜರಾತಿ",
        "No meetings yet" => "ಇನ್ನೂ ಸಭೆಗಳಿಲ್ಲ",
        "Farmers reached" => "ತಲುಪಿದ ರೈತರು",
        "New farmers added" => "ಹೊಸದಾಗಿ ಸೇರಿದ ರೈತರು",
        "Start a meeting and attendance will show up here." => "ಸಭೆ ಆರಂಭಿಸಿದ ನಂತರ ಹಾಜರಾತಿ ಇಲ್ಲಿ ಕಾಣಿಸುತ್ತದೆ.",
        "Nothing here yet" => "ಇಲ್ಲಿ ಇನ್ನೂ ಏನೂ ಇಲ್ಲ",
        "Meetings you record will be listed here." => "ನೀವು ದಾಖಲಿಸುವ ಸಭೆಗಳು ಇಲ್ಲಿ ಕಾಣಿಸುತ್ತವೆ.",
        "No topic" => "ವಿಷಯ ಇಲ್ಲ",
        "Minutes" => "ನಡಾವಳಿ",
        "Open action items" => "ಬಾಕಿ ಇರುವ ಕೆಲಸಗಳು",
        "Agreed in meeting minutes" => "ಸಭೆಯ ನಡಾವಳಿಯಲ್ಲಿ ಒಪ್ಪಿದವು",
        "Mark done" => "ಮುಗಿದಿದೆ ಎಂದು ಗುರುತಿಸಿ",
        "Marked done" => "ಮುಗಿದಿದೆ",
        "No FIG matches" => "ಹೊಂದುವ FIG ಇಲ್ಲ",
        "Not met yet" => "ಇನ್ನೂ ಸಭೆ ನಡೆದಿಲ್ಲ",
        "not met yet" => "ಇನ್ನೂ ಸಭೆ ನಡೆದಿಲ್ಲ",
        "Start" => "ಆರಂಭಿಸಿ",
        "Start a meeting" => "ಸಭೆ ಆರಂಭಿಸಿ",
        "Attendance by meeting" => "ಸಭೆವಾರು ಹಾಜರಾತಿ",
        "Farmers present, last 12 meetings" => "ಕೊನೆಯ 12 ಸಭೆಗಳ ಹಾಜರಾತಿ",
        "Recent meetings" => "ಇತ್ತೀಚಿನ ಸಭೆಗಳು",
        "FIG coverage" => "FIG ವಾರು ಸ್ಥಿತಿ",
        "Groups not met for longest come first" => "ಹೆಚ್ಚು ದಿನಗಳಿಂದ ಸಭೆ ನಡೆಯದ ಗುಂಪುಗಳು ಮೊದಲು",
        "Filter FIGs" => "FIG ಹುಡುಕಿ",
        "Members" => "ಸದಸ್ಯರು",
        "Meetings" => "ಸಭೆಗಳು",
        "Last met" => "ಕೊನೆಯ ಸಭೆ",
        "Avg. turnout" => "ಸರಾಸರಿ ಹಾಜರಾತಿ",
        "FIG" => "FIG",
        // meeting / attendance
        "Not in the list?" => "ಪಟ್ಟಿಯಲ್ಲಿ ಇಲ್ಲವೇ?",
        "Present" => "ಹಾಜರಿದ್ದಾರೆ",
        "Tap to mark present · Enter picks the first" => "ಹಾಜರಿ ಗುರುತಿಸಲು ಒತ್ತಿ · Enter = ಮೊದಲ ಹೆಸರು",
        "Register new farmer" => "ಹೊಸ ರೈತರನ್ನು ನೋಂದಾಯಿಸಿ",
        "No members on record" => "ದಾಖಲೆಯಲ್ಲಿ ಸದಸ್ಯರಿಲ್ಲ",
        "Also attended" => "ಇತರರೂ ಹಾಜರಿದ್ದರು",
        "Other FIGs & new farmers" => "ಇತರ FIG ಮತ್ತು ಹೊಸ ರೈತರು",
        "Meeting deleted" => "ಸಭೆ ಅಳಿಸಲಾಗಿದೆ",
        "Search any farmer in this FPO" => "ಈ FPO ರೈತರನ್ನು ಹುಡುಕಿ",
        "Clear search" => "ಹುಡುಕಾಟ ಅಳಿಸಿ",
        "FIG members" => "FIG ಸದಸ್ಯರು",
        "Export this meeting" => "ಈ ಸಭೆಯನ್ನು ಡೌನ್‌ಲೋಡ್ ಮಾಡಿ",
        "Delete meeting" => "ಸಭೆ ಅಳಿಸಿ",
        "New farmer" => "ಹೊಸ ರೈತ",
        "Done" => "ಮುಗಿಯಿತು",
        "Back to dashboard" => "ಮುಖಪುಟಕ್ಕೆ ಹಿಂತಿರುಗಿ",
        "present" => "ಹಾಜರು",
        "Meeting" => "ಸಭೆ",
        "Attendance" => "ಹಾಜರಾತಿ",
        // minutes
        "Meeting not found" => "ಸಭೆ ಸಿಗಲಿಲ್ಲ",
        "Remove" => "ತೆಗೆದುಹಾಕಿ",
        "Remove this action item?" => "ಈ ಕೆಲಸವನ್ನು ತೆಗೆದುಹಾಕಬೇಕೇ?",
        "Saved on this phone · not uploaded yet" => "ಈ ಫೋನ್‌ನಲ್ಲಿ ಉಳಿಸಲಾಗಿದೆ · ಇನ್ನೂ ಅಪ್‌ಲೋಡ್ ಆಗಿಲ್ಲ",
        "Synced" => "ಸಿಂಕ್ ಆಗಿದೆ",
        "Topic / agenda" => "ವಿಷಯ / ಕಾರ್ಯಸೂಚಿ",
        "Or type a topic" => "ಅಥವಾ ವಿಷಯವನ್ನು ಬರೆಯಿರಿ",
        "What was discussed" => "ಏನು ಚರ್ಚಿಸಲಾಯಿತು",
        "Main points, questions farmers raised, information shared…" => "ಮುಖ್ಯ ಅಂಶಗಳು, ರೈತರು ಕೇಳಿದ ಪ್ರಶ್ನೆಗಳು, ಹಂಚಿಕೊಂಡ ಮಾಹಿತಿ…",
        "What the group agreed" => "ಗುಂಪು ಒಪ್ಪಿಕೊಂಡದ್ದು",
        "Decisions taken" => "ತೆಗೆದುಕೊಂಡ ನಿರ್ಧಾರಗಳು",
        "Action items" => "ಮಾಡಬೇಕಾದ ಕೆಲಸಗಳು",
        "Who does what, by when" => "ಯಾರು, ಏನು, ಯಾವಾಗದೊಳಗೆ",
        "Add an action item" => "ಕೆಲಸ ಸೇರಿಸಿ",
        "Action item" => "ಕೆಲಸ",
        "Who" => "ಯಾರು",
        "By when" => "ಯಾವಾಗದೊಳಗೆ",
        "Add" => "ಸೇರಿಸಿ",
        "Next meeting" => "ಮುಂದಿನ ಸಭೆ",
        "Print / PDF" => "ಮುದ್ರಿಸಿ / PDF",
        "Share" => "ಹಂಚಿಕೊಳ್ಳಿ",
        "Minutes of FIG meeting" => "FIG ಸಭೆಯ ನಡಾವಳಿ",
        "Date" => "ದಿನಾಂಕ",
        "Topic" => "ವಿಷಯ",
        "Recorded by" => "ದಾಖಲಿಸಿದವರು",
        "Discussion" => "ಚರ್ಚೆ",
        "Decisions" => "ನಿರ್ಧಾರಗಳು",
        "Action" => "ಕೆಲಸ",
        "Status" => "ಸ್ಥಿತಿ",
        "Open" => "ಬಾಕಿ",
        "Next meeting: " => "ಮುಂದಿನ ಸಭೆ: ",
        "Attendance register" => "ಹಾಜರಾತಿ ವಹಿ",
        "Folio" => "ಫೋಲಿಯೋ",
        "Name" => "ಹೆಸರು",
        "Father / husband" => "ತಂದೆ / ಪತಿ",
        "Village" => "ಗ್ರಾಮ",
        "Signature" => "ಸಹಿ",
        // top bar
        "FIG meetings" => "FIG ಸಭೆಗಳು",
        "Dashboard" => "ಮುಖಪುಟ",
        "Settings" => "ಸೆಟ್ಟಿಂಗ್ಸ್",
        "Sync off" => "ಸಿಂಕ್ ಆಫ್",
        "Syncing…" => "ಸಿಂಕ್ ಆಗುತ್ತಿದೆ…",
        "Offline" => "ಇಂಟರ್ನೆಟ್ ಇಲ್ಲ",
        "Sync failed" => "ಸಿಂಕ್ ವಿಫಲವಾಯಿತು",
        "Tap to sync now" => "ಈಗ ಸಿಂಕ್ ಮಾಡಲು ಒತ್ತಿ",
        "Undo" => "ರದ್ದುಮಾಡಿ",
        "pending" => "ಬಾಕಿ",
        "New" => "ಹೊಸಬರು",
        "Close" => "ಮುಚ್ಚಿ",
        // dialogs
        "This FIG already has a meeting on this date. Opened it." => "ಈ ದಿನಾಂಕದಂದು ಈ FIG ಸಭೆ ಈಗಾಗಲೇ ಇದೆ. ಅದನ್ನು ತೆರೆಯಲಾಗಿದೆ.",
        "Which FIG?" => "ಯಾವ FIG?",
        "Type FIG or village name" => "FIG ಅಥವಾ ಗ್ರಾಮದ ಹೆಸರು",
        "Search FIGs" => "FIG ಹುಡುಕಿ",
        "(optional)" => "(ಐಚ್ಛಿಕ)",
        "Cancel" => "ರದ್ದುಮಾಡಿ",
        "Take attendance" => "ಹಾಜರಾತಿ ತೆಗೆದುಕೊಳ್ಳಿ",
        "They will be added to this FPO and marked present. The folio number is given when this phone syncs." => "ಇವರನ್ನು ಈ FPO ಪಟ್ಟಿಗೆ ಸೇರಿಸಿ ಹಾಜರಿ ಗುರುತಿಸಲಾಗುತ್ತದೆ. ಫೋನ್ ಸಿಂಕ್ ಆದಾಗ ಫೋಲಿಯೋ ಸಂಖ್ಯೆ ನೀಡಲಾಗುತ್ತದೆ.",
        "Farmer name" => "ರೈತರ ಹೆಸರು",
        "Enter the farmer's name" => "ರೈತರ ಹೆಸರನ್ನು ನಮೂದಿಸಿ",
        "Mobile number" => "ಮೊಬೈಲ್ ಸಂಖ್ಯೆ",
        "(recommended)" => "(ಶಿಫಾರಸು)",
        "10-digit mobile" => "10 ಅಂಕಿಯ ಸಂಖ್ಯೆ",
        "Mobile number should be 10 digits" => "ಮೊಬೈಲ್ ಸಂಖ್ಯೆ 10 ಅಂಕಿಗಳಿರಬೇಕು",
        "Already registered? Check before adding" => "ಈಗಾಗಲೇ ನೋಂದಾಯಿತರೇ? ಸೇರಿಸುವ ಮೊದಲು ಪರಿಶೀಲಿಸಿ",
        "Same mobile number" => "ಅದೇ ಮೊಬೈಲ್ ಸಂಖ್ಯೆ",
        "Similar name" => "ಹೋಲುವ ಹೆಸರು",
        "Mark present" => "ಹಾಜರಿ ಗುರುತಿಸಿ",
        "Father / husband name" => "ತಂದೆ / ಪತಿಯ ಹೆಸರು",
        "Gender" => "ಲಿಂಗ",
        "Male" => "ಪುರುಷ",
        "Female" => "ಮಹಿಳೆ",
        "Add & mark present" => "ಸೇರಿಸಿ ಹಾಜರಿ ಗುರುತಿಸಿ",
        "Folio no." => "ಫೋಲಿಯೋ ಸಂಖ್ಯೆ",
        "Panchayat" => "ಪಂಚಾಯಿತಿ",
        "Mobile" => "ಮೊಬೈಲ್",
        "Age" => "ವಯಸ್ಸು",
        "Land" => "ಭೂಮಿ",
        "Category" => "ವರ್ಗ",
        "Joined FPO" => "FPO ಸೇರಿದ ದಿನಾಂಕ",
        "No meetings attended yet." => "ಇನ್ನೂ ಯಾವುದೇ ಸಭೆಗೆ ಹಾಜರಾಗಿಲ್ಲ.",
        "Registered at a meeting" => "ಸಭೆಯಲ್ಲಿ ನೋಂದಾಯಿಸಿದವರು",
        "Call" => "ಕರೆ ಮಾಡಿ",
        // settings
        "Saved" => "ಉಳಿಸಲಾಗಿದೆ",
        "Link copied" => "ಲಿಂಕ್ ನಕಲಿಸಲಾಗಿದೆ",
        "Could not copy" => "ನಕಲಿಸಲು ಆಗಲಿಲ್ಲ",
        "Sync is off. Add the access key below." => "ಸಿಂಕ್ ಆಫ್ ಆಗಿದೆ. ಕೆಳಗೆ ಪ್ರವೇಶ ಕೀ ಸೇರಿಸಿ.",
        "No internet. Changes are saved on this phone." => "ಇಂಟರ್ನೆಟ್ ಇಲ್ಲ. ಬದಲಾವಣೆಗಳು ಈ ಫೋನ್‌ನಲ್ಲಿ ಉಳಿದಿವೆ.",
        "Sync failed:" => "ಸಿಂಕ್ ವಿಫಲ:",
        "Connected to the private data repository." => "ಖಾಸಗಿ ದತ್ತಾಂಶ ಭಂಡಾರಕ್ಕೆ ಸಂಪರ್ಕಗೊಂಡಿದೆ.",
        "Everything is synced." => "ಎಲ್ಲವೂ ಸಿಂಕ್ ಆಗಿದೆ.",
        "Organizer" => "ಸಂಘಟಕರು",
        "Your name" => "ನಿಮ್ಮ ಹೆಸರು",
        "Save" => "ಉಳಿಸಿ",
        "Language" => "ಭಾಷೆ",
        "Change FPO" => "FPO ಬದಲಿಸಿ",
        "Sync" => "ಸಿಂಕ್",
        "Sync now" => "ಈಗ ಸಿಂಕ್ ಮಾಡಿ",
        "Access key" => "ಪ್ರವೇಶ ಕೀ",
        "Hide" => "ಮರೆಮಾಡಿ",
        "Show" => "ತೋರಿಸಿ",
        "A GitHub fine-grained token with Contents: read & write on the private data repository only. If a phone is lost, revoke the token on GitHub and share a new one." => "ಖಾಸಗಿ ದತ್ತಾಂಶ ಭಂಡಾರದಲ್ಲಿ ಮಾತ್ರ Contents: read & write ಅನುಮತಿ ಇರುವ GitHub token. ಫೋನ್ ಕಳೆದುಹೋದರೆ GitHub ನಲ್ಲಿ token ರದ್ದುಪಡಿಸಿ ಹೊಸದನ್ನು ಹಂಚಿಕೊಳ್ಳಿ.",
        "Advanced" => "ಸುಧಾರಿತ",
        "Suggested by your setup link or earlier use of this app:" => "ನಿಮ್ಮ ಸೆಟಪ್ ಲಿಂಕ್ ಅಥವಾ ಈ ಆ್ಯಪ್‌ನ ಹಿಂದಿನ ಬಳಕೆಯ ಪ್ರಕಾರ ಸಲಹೆ:",
        "Change" => "ಬದಲಿಸಿ",
        "App version" => "ಆ್ಯಪ್ ಆವೃತ್ತಿ",
        "Data repository" => "ದತ್ತಾಂಶ ಭಂಡಾರ",
        "Save & sync" => "ಉಳಿಸಿ ಸಿಂಕ್ ಮಾಡಿ",
        "Add another organizer" => "ಇನ್ನೊಬ್ಬ ಸಂಘಟಕರನ್ನು ಸೇರಿಸಿ",
        "Send them a setup link: it opens the app with the access key and this FPO filled in. Anyone with the link can see and change farmer details, so send it only to organizers, one to one." => "ಸೆಟಪ್ ಲಿಂಕ್ ಕಳುಹಿಸಿ: ಅದು ಪ್ರವೇಶ ಕೀ ಮತ್ತು ಈ FPO ತುಂಬಿದಂತೆ ಆ್ಯಪ್ ತೆರೆಯುತ್ತದೆ. ಲಿಂಕ್ ಇರುವ ಯಾರಾದರೂ ರೈತರ ವಿವರಗಳನ್ನು ನೋಡಬಹುದು ಮತ್ತು ಬದಲಿಸಬಹುದು; ಆದ್ದರಿಂದ ಸಂಘಟಕರಿಗೆ ಮಾತ್ರ, ಪ್ರತ್ಯೇಕವಾಗಿ ಕಳುಹಿಸಿ.",
        "Share setup link" => "ಸೆಟಪ್ ಲಿಂಕ್ ಹಂಚಿಕೊಳ್ಳಿ",
        "Copy" => "ನಕಲಿಸಿ",
        "Data" => "ದತ್ತಾಂಶ",
        "Attendance and minutes are saved on this phone first and sent to the private data repository whenever there is internet." => "ಹಾಜರಾತಿ ಮತ್ತು ನಡಾವಳಿ ಮೊದಲು ಈ ಫೋನ್‌ನಲ್ಲಿ ಉಳಿಯುತ್ತವೆ; ಇಂಟರ್ನೆಟ್ ಸಿಕ್ಕಾಗ ಖಾಸಗಿ ದತ್ತಾಂಶ ಭಂಡಾರಕ್ಕೆ ಕಳುಹಿಸಲಾಗುತ್ತದೆ.",
        "Attendance (CSV)" => "ಹಾಜರಾತಿ (CSV)",
        "Minutes (CSV)" => "ನಡಾವಳಿ (CSV)",
        // setup
        "Attendance and minutes for Farmer Interest Groups" => "ರೈತ ಆಸಕ್ತಿ ಗುಂಪುಗಳ ಸಭೆಗಳ ಹಾಜರಾತಿ ಮತ್ತು ನಡಾವಳಿ",
        "Saved with every attendance and minutes you record." => "ನೀವು ದಾಖಲಿಸುವ ಪ್ರತಿ ಹಾಜರಾತಿ ಮತ್ತು ನಡಾವಳಿಯೊಂದಿಗೆ ಉಳಿಸಲಾಗುತ್ತದೆ.",
        "Please enter your name" => "ದಯವಿಟ್ಟು ನಿಮ್ಮ ಹೆಸರನ್ನು ನಮೂದಿಸಿ",
        "Access key received from your setup link." => "ಸೆಟಪ್ ಲಿಂಕ್‌ನಿಂದ ಪ್ರವೇಶ ಕೀ ಪಡೆಯಲಾಗಿದೆ.",
        "(from your coordinator)" => "(ಸಂಯೋಜಕರಿಂದ ಪಡೆಯಿರಿ)",
        "Farmer details are private. The key lets this phone read and save them. Or open the setup link your coordinator sent." => "ರೈತರ ವಿವರಗಳು ಖಾಸಗಿ. ಈ ಕೀ ಮೂಲಕ ಮಾತ್ರ ಈ ಫೋನ್ ಅವುಗಳನ್ನು ಓದಿ ಉಳಿಸಬಹುದು. ಅಥವಾ ಸಂಯೋಜಕರು ಕಳುಹಿಸಿದ ಸೆಟಪ್ ಲಿಂಕ್ ತೆರೆಯಿರಿ.",
        "Enter the access key" => "ಪ್ರವೇಶ ಕೀ ನಮೂದಿಸಿ",
        "Continue" => "ಮುಂದುವರಿಸಿ",
        "Enter a different key" => "ಬೇರೆ ಕೀ ನಮೂದಿಸಿ",
        "Try again" => "ಮತ್ತೆ ಪ್ರಯತ್ನಿಸಿ",
        "No internet" => "ಇಂಟರ್ನೆಟ್ ಇಲ್ಲ",
        "Connect once to download the farmer list. After that the app works without internet." => "ರೈತರ ಪಟ್ಟಿ ಡೌನ್‌ಲೋಡ್ ಮಾಡಲು ಒಮ್ಮೆ ಇಂಟರ್ನೆಟ್‌ಗೆ ಸಂಪರ್ಕಿಸಿ. ನಂತರ ಆ್ಯಪ್ ಇಂಟರ್ನೆಟ್ ಇಲ್ಲದೆಯೂ ಕೆಲಸ ಮಾಡುತ್ತದೆ.",
        "Which FPO do you work with?" => "ನೀವು ಯಾವ FPO ಜೊತೆ ಕೆಲಸ ಮಾಡುತ್ತೀರಿ?",
        "Only this FPO's farmer list is kept on the phone. You can change it later in Settings." => "ಈ FPO ರೈತರ ಪಟ್ಟಿ ಮಾತ್ರ ಫೋನ್‌ನಲ್ಲಿ ಇರುತ್ತದೆ. ನಂತರ ಸೆಟ್ಟಿಂಗ್ಸ್‌ನಲ್ಲಿ ಬದಲಿಸಬಹುದು.",
        "Search FPO" => "FPO ಹುಡುಕಿ",
        "Choose a different FPO" => "ಬೇರೆ FPO ಆಯ್ಕೆಮಾಡಿ",
        "Connecting to the FPO data…" => "FPO ದತ್ತಾಂಶಕ್ಕೆ ಸಂಪರ್ಕಿಸುತ್ತಿದೆ…",
        "Downloading the farmer list…" => "ರೈತರ ಪಟ್ಟಿ ಡೌನ್‌ಲೋಡ್ ಆಗುತ್ತಿದೆ…",
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    /// Every fixed UI text (`st.tx("…", …)` / `l("…", …)` / sort and loading labels) must have Kannada.
    #[test]
    fn every_ui_text_has_kannada() {
        let sources = [
            include_str!("views/mod.rs"),
            include_str!("views/home.rs"),
            include_str!("views/meeting.rs"),
            include_str!("views/minutes.rs"),
            include_str!("views/modals.rs"),
            include_str!("views/farmers.rs"),
            include_str!("views/settings.rs"),
            include_str!("views/setup.rs"),
        ];
        let mut missing = vec![];
        for src in sources {
            // the first string literal after each marker is the English text
            for marker in ["st.tx(", " l(", "sort_btn(Sort::", "waiting_en=", "text_box("] {
                for chunk in src.split(marker).skip(1) {
                    let Some(open) = chunk.find('"') else { continue };
                    // only if the literal is among this call's first arguments (not far away in other code)
                    if chunk[..open].contains(';') || chunk[..open].contains('{') {
                        continue;
                    }
                    let rest = &chunk[open + 1..];
                    if let Some(end) = rest.find('"') {
                        let en = &rest[..end];
                        if !en.is_empty() && super::text(en).is_none() && en != "English" {
                            missing.push(en.to_string());
                        }
                    }
                }
            }
        }
        missing.sort();
        missing.dedup();
        assert!(missing.is_empty(), "no Kannada for: {missing:#?}");
    }
}
