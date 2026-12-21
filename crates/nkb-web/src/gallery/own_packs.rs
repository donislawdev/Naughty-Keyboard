//! The gallery's states of the tester's own packs: the window that imports a
//! folder of them, and the panel and "Find a value" with them imported.

use super::states::state;
use super::{Browser, State, TODAY};
use crate::state::{Settings, Way};

/// The copy of a folder `team-packs` holding `files`, each by its name and
/// its text, as the panel's import makes it.
fn copy_of(files: &[(&str, &str)]) -> String {
    let paths: Vec<String> = files
        .iter()
        .map(|(name, _)| format!("team-packs/{name}"))
        .collect();
    let sizes: Vec<f64> = files.iter().map(|(_, text)| text.len() as f64).collect();
    let read = crate::imported::plan(&paths, &sizes).expect("a plan").read;
    let bytes: Vec<u8> = read.iter().flat_map(|at| files[*at].1.bytes()).collect();
    let lengths: Vec<u32> = read
        .iter()
        .map(|at| u32::try_from(files[*at].1.len()).expect("a short text"))
        .collect();
    crate::imported::copy(&paths, &sizes, &bytes, &lengths, crate::day(TODAY))
        .expect("imported")
        .write()
}

/// A folder of the tester's packs: one of their own, one that takes the
/// place of the built-in `whitespace` and does not load, and a file named
/// in a way no pack is.
fn team_packs() -> String {
    let (_, whitespace) = nkb_adapters::BUILT_IN_PACKS[0];
    let names = whitespace
        .replacen("\"whitespace\"", "\"checkout-names\"", 1)
        .replacen("\"Whitespace\"", "\"Checkout names\"", 1);
    copy_of(&[
        ("checkout-names.toml", &names),
        (
            "whitespace.toml",
            "format = 1\n\n[pack]\nid = \"whitespace\"\n",
        ),
        ("Release notes.toml", ""),
    ])
}

/// A state with the pack folder window open over "Find a value", over the
/// copy `packs`, saying `news` - the module's JSON of what came of the last
/// click, or `null`.
fn folder(name: &'static str, packs: &str, news: &str, shows: &'static str) -> State {
    State {
        packs: packs.to_owned(),
        find: Some(String::new()),
        folder: Some(news.to_owned()),
        ..state(name, Browser::Chrome, ("", ""), &[], shows)
    }
}

/// The states of the tester's own packs: the window that imports them, and
/// the panel and "Find a value" with them imported.
pub(super) fn own_packs() -> [State; 5] {
    let packs = team_packs();
    let mine = Settings {
        pack: Some("checkout-names".to_owned()),
        way: Way::Replace,
        ..Settings::default()
    }
    .write();
    [
        folder("folder-none", "", "null", "No folder is imported"),
        folder(
            "folder-imported",
            &packs,
            &crate::folder_news("imported", "team-packs", ""),
            "whitespace, does not load",
        ),
        folder(
            "folder-refused",
            "",
            &crate::import_plan(
                (0..=nkb_adapters::pack_folder::FOLDER_FILES_LIMIT)
                    .map(|at| format!("downloads/pack-{at}.toml"))
                    .collect(),
                vec![1.0; nkb_adapters::pack_folder::FOLDER_FILES_LIMIT + 1],
            ),
            "Is it the right folder?",
        ),
        State {
            packs: packs.clone(),
            ..state(
                "own-pack-in-use",
                Browser::Firefox,
                (&mine, ""),
                &[],
                "Checkout names",
            )
        },
        State {
            packs,
            ..state(
                "own-pack-broken",
                Browser::Firefox,
                ("", ""),
                &[],
                "does not load, so another pack is in use",
            )
        },
    ]
}
