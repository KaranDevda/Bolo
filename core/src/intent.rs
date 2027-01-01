//! Understands one kind of request, "open an app", plus stop, yes and no. See ADR-0004.

use crate::apps::{Catalog, Match};
use bolo_policy::AppRef;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Language {
    English,
    Hindi,
    Hinglish,
}

/// One transcript of the same audio. `hindi` says which language the recogniser was told to use.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Reading {
    pub hindi: bool,
    pub text: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Intent {
    Stop,
    Yes,
    No,
    Open(AppRef),
    /// Close to one or two installed apps, but not certain.
    Unsure(Vec<AppRef>),
    /// "Open", and nothing else.
    OpenWhat,
    UnknownApp(String),
    /// "Don't open Finder."
    DoNot,
    Other,
}

const STOP: &[&str] = &[
    "stop",
    "ruko",
    "ruk",
    "rukjao",
    "rukiye",
    "bas",
    "cancel",
    "रुको",
    "रुक",
    "रुकिए",
    "बस",
    "स्टॉप",
];
const STOP_TRAIL: &[&str] = &["jao", "जाओ", "karo", "करो", "please", "it", "now", "ab", "अब"];
const YES: &[&str] = &[
    "yes",
    "yeah",
    "yep",
    "sure",
    "ok",
    "okay",
    "haan",
    "han",
    "haa",
    "ji",
    "हाँ",
    "हां",
    "हा",
    "जी",
    "ओके",
];
const NO: &[&str] = &["no", "nope", "nahi", "nahin", "नहीं", "नही", "ना"];
const NEGATION: &[&str] =
    &["dont", "not", "never", "mat", "nahi", "nahin", "मत", "नहीं", "नही", "न"];
const OPEN_ENGLISH: &[&str] = &["open", "launch", "start"];
/// Includes the ways recognisers commonly mishear "kholo".
const OPEN_HINGLISH: &[&str] =
    &["kholo", "khol", "kholna", "kholiye", "kholdo", "kolo", "khole", "chalao", "chalu"];
const OPEN_HINDI: &[&str] = &[
    "खोलो",
    "खोल",
    "खोलिए",
    "खोलना",
    "खोलोना",
    "खोलदो",
    "खोलें",
    "कोलो",
    "ओपन",
    "चलाओ",
    "चालू",
    "लॉन्च",
];
const FILLER: &[&str] = &[
    "please",
    "the",
    "my",
    "app",
    "application",
    "up",
    "can",
    "could",
    "you",
    "hey",
    "bolo",
    "ko",
    "zara",
    "do",
    "de",
    "dena",
    "karo",
    "kar",
    "na",
    "ab",
    "now",
    "for",
    "me",
    "mujhe",
    "mera",
    "meri",
    "abhi",
    "bhai",
    "yaar",
    "karna",
    "dijiye",
    "hai",
    "kya",
    "aap",
    "sakte",
    "sakti",
    "hain",
    "को",
    "दो",
    "दे",
    "देना",
    "करो",
    "कर",
    "ना",
    "ज़रा",
    "जरा",
    "प्लीज",
    "प्लीज़",
    "ऐप",
    "एप",
    "मेरा",
    "बोलो",
    "अब",
    "अभी",
    "मुझे",
    "मेरी",
    "भाई",
    "यार",
    "करना",
    "दीजिए",
    "दीजिये",
    "है",
    "क्या",
    "आप",
    "सकते",
    "सकती",
    "हैं",
];

/// Lowercase words, keeping Devanagari vowel signs attached and dropping punctuation.
pub fn words(text: &str) -> Vec<String> {
    let kept: String = text
        .to_lowercase()
        .chars()
        .filter(|c| !matches!(c, '\'' | '’' | '\u{200c}' | '\u{200d}'))
        .map(|c| {
            let devanagari = ('\u{0900}'..='\u{097f}').contains(&c) && !matches!(c, '।' | '॥');
            if c.is_alphanumeric() || devanagari { c } else { ' ' }
        })
        .collect();
    kept.split_whitespace().map(str::to_owned).collect()
}

fn any(words: &[String], list: &[&str]) -> bool {
    words.iter().any(|w| list.contains(&w.as_str()))
}
fn all(words: &[String], lists: &[&[&str]]) -> bool {
    words.iter().all(|w| lists.iter().any(|l| l.contains(&w.as_str())))
}

struct Parsed {
    intent: Intent,
    language: Language,
}

fn parse(reading: &Reading, catalog: &Catalog) -> Parsed {
    let w = words(&reading.text);
    let hinglish = any(&w, OPEN_HINGLISH) || any(&w, &["ruko", "haan", "nahi", "nahin", "mat"]);
    let language = match (reading.hindi, hinglish) {
        (true, _) => Language::Hindi,
        (false, true) => Language::Hinglish,
        (false, false) => Language::English,
    };
    let intent = if w.is_empty() {
        Intent::Other
    } else if any(&w, STOP) && all(&w, &[STOP, STOP_TRAIL]) {
        Intent::Stop
    } else if all(&w, &[YES]) {
        Intent::Yes
    } else if all(&w, &[NO]) {
        Intent::No
    } else {
        parse_open(&w, catalog)
    };
    Parsed { intent, language }
}

fn parse_open(w: &[String], catalog: &Catalog) -> Intent {
    let is_verb = |x: &String| {
        [OPEN_ENGLISH, OPEN_HINGLISH, OPEN_HINDI].iter().any(|l| l.contains(&x.as_str()))
    };
    if !w.iter().any(is_verb) {
        return Intent::Other;
    }
    if any(w, NEGATION) {
        return Intent::DoNot;
    }
    let mut target: Vec<&str> = w.iter().filter(|x| !is_verb(x)).map(String::as_str).collect();
    while target.first().is_some_and(|x| FILLER.contains(x)) {
        target.remove(0);
    }
    while target.last().is_some_and(|x| FILLER.contains(x)) {
        target.pop();
    }
    if target.is_empty() {
        return Intent::OpenWhat;
    }
    match catalog.find(&target.join(" ")) {
        Match::Exact(app) => Intent::Open(app),
        Match::Close(apps) => Intent::Unsure(apps),
        Match::None => Intent::UnknownApp(target.join(" ")),
    }
}

/// Picks the reading that makes the most sense. Anything that prevents an action wins over
/// anything that causes one.
pub fn interpret(readings: &[Reading], catalog: &Catalog) -> (Intent, Language) {
    let parsed: Vec<Parsed> = readings.iter().map(|r| parse(r, catalog)).collect();
    let first = |test: fn(&Intent) -> bool| parsed.iter().find(|p| test(&p.intent));

    for test in [
        (|i| matches!(i, Intent::Stop)) as fn(&Intent) -> bool,
        |i| matches!(i, Intent::DoNot),
        |i| matches!(i, Intent::No),
        |i| matches!(i, Intent::Yes),
    ] {
        if let Some(p) = first(test) {
            return (p.intent.clone(), p.language);
        }
    }

    // Two readings naming different installed apps is a doubt, not a choice to make silently.
    let mut opens = parsed.iter().filter_map(|p| match &p.intent {
        Intent::Open(app) => Some((app, p.language)),
        _ => None,
    });
    if let Some((app, language)) = opens.next() {
        return match opens.find(|(other, _)| *other != app) {
            Some((other, _)) => (Intent::Unsure(vec![app.clone(), other.clone()]), language),
            None => (Intent::Open(app.clone()), language),
        };
    }
    for test in [
        (|i| matches!(i, Intent::Unsure(_))) as fn(&Intent) -> bool,
        |i| matches!(i, Intent::UnknownApp(_)),
        |i| matches!(i, Intent::OpenWhat),
    ] {
        if let Some(p) = first(test) {
            return (p.intent.clone(), p.language);
        }
    }
    (Intent::Other, parsed.first().map_or(Language::English, |p| p.language))
}
