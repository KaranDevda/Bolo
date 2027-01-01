use bolo_core::apps::{Catalog, Match};
use bolo_core::intent::{Intent, Language, Reading, interpret};
use bolo_policy::AppRef;

fn app(id: &str, name: &str) -> AppRef {
    AppRef { bundle_id: id.into(), name: name.into() }
}
fn finder() -> AppRef {
    app("com.apple.finder", "Finder")
}
fn notes() -> AppRef {
    app("com.apple.Notes", "Notes")
}
fn chrome() -> AppRef {
    app("com.google.Chrome", "Google Chrome")
}
fn catalog() -> Catalog {
    Catalog::new(vec![
        finder(),
        notes(),
        chrome(),
        app("com.microsoft.VSCode", "Visual Studio Code"),
        app("com.apple.calculator", "Calculator"),
        app("com.apple.Photos", "Photos"),
    ])
}
fn hear(en: &str, hi: &str) -> (Intent, Language) {
    let readings: Vec<Reading> = [(false, en), (true, hi)]
        .into_iter()
        .filter(|(_, t)| !t.is_empty())
        .map(|(hindi, t)| Reading { hindi, text: t.into() })
        .collect();
    interpret(&readings, &catalog())
}

#[test]
fn opens_apps_in_three_languages() {
    for (en, hi, app, language) in [
        ("Open Finder.", "", finder(), Language::English),
        (
            "Please open the calculator app",
            "",
            app("com.apple.calculator", "Calculator"),
            Language::English,
        ),
        (
            "Can you launch VS Code?",
            "",
            app("com.microsoft.VSCode", "Visual Studio Code"),
            Language::English,
        ),
        ("Finder kholo", "", finder(), Language::Hinglish),
        ("Chrome khol do na", "", chrome(), Language::Hinglish),
        ("", "फाइंडर खोलो।", finder(), Language::Hindi),
        ("", "ज़रा क्रोम को खोल दो", chrome(), Language::Hindi),
        ("", "नोट्स ओपन करो", notes(), Language::Hindi),
    ] {
        assert_eq!(hear(en, hi), (Intent::Open(app), language), "{en}{hi}");
    }
}

#[test]
fn a_sensible_reading_beats_a_nonsense_one() {
    assert_eq!(hear("Notes. Call her.", "नोट्स खोलो।").0, Intent::Open(notes()));
    assert_eq!(hear("Open Finder.", "अपन फिंदर खोलो।").0, Intent::Open(finder()));
}

#[test]
fn stop_is_heard_in_any_reading_even_beside_a_command() {
    for (en, hi) in [
        ("Stop.", "स्टॉप"),
        ("Look-O.", "रुको।"),
        ("Bus.", "बस।"),
        ("ruk jao", ""),
        ("Open Finder", "रुको"),
    ] {
        assert_eq!(hear(en, hi).0, Intent::Stop, "{en} {hi}");
    }
}

#[test]
fn being_told_not_to_open_something_never_opens_it() {
    for (en, hi) in [
        ("Don't open Finder", ""),
        ("Finder mat kholo", ""),
        ("", "फाइंडर मत खोलो"),
        ("Open Finder", "फाइंडर मत खोलो"),
    ] {
        assert_eq!(hear(en, hi).0, Intent::DoNot, "{en} {hi}");
    }
}

#[test]
fn a_near_miss_is_a_question() {
    assert_eq!(hear("Open Kinder", "").0, Intent::Unsure(vec![finder()]));
    assert_eq!(hear("Open Photo", "").0, Intent::Unsure(vec![app("com.apple.Photos", "Photos")]));
}

#[test]
fn readings_that_disagree_are_a_question() {
    assert_eq!(hear("Open Notes", "क्रोम खोलो").0, Intent::Unsure(vec![notes(), chrome()]));
}

#[test]
fn what_is_not_understood_is_not_guessed() {
    assert_eq!(
        hear("Open Photoshop Elements", "").0,
        Intent::UnknownApp("photoshop elements".into())
    );
    assert_eq!(
        hear("Open Finder and Chrome", "").0,
        Intent::UnknownApp("finder and chrome".into())
    );
    assert_eq!(hear("Open", "").0, Intent::OpenWhat);
    assert_eq!(hear("Delete all my files", "").0, Intent::Other);
    assert_eq!(hear("Finder", "").0, Intent::Other);
    assert_eq!(hear("", "").0, Intent::Other);
}

#[test]
fn yes_and_no() {
    assert_eq!(hear("Haan.", "हाँ").0, Intent::Yes);
    assert_eq!(hear("Yes, okay", "").0, Intent::Yes);
    assert_eq!(hear("Nahi", "नहीं").0, Intent::No);
    assert_eq!(hear("Yes", "नहीं").0, Intent::No, "a refusal wins when readings disagree");
}

#[test]
fn two_apps_with_one_name_are_a_question() {
    let c = Catalog::new(vec![app("a.notes", "Notes"), notes()]);
    assert!(matches!(c.find("notes"), Match::Close(v) if v.len() == 2));
}

#[test]
fn a_name_is_only_ever_matched_against_installed_apps() {
    let c = Catalog::new(vec![notes()]);
    assert_eq!(c.find("finder"), Match::None);
    assert_eq!(c.find("-b com.apple.finder; rm -rf ~"), Match::None);
}
