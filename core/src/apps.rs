//! Matches a spoken name to an app that is actually installed.

use crate::intent::words;
use bolo_policy::AppRef;
use std::collections::BTreeMap;

const ALIASES: &str = include_str!("../../adapters/system_apps/aliases.toml");
/// Similar enough to ask about. Never similar enough to act on.
const CLOSE: f64 = 0.72;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Match {
    Exact(AppRef),
    Close(Vec<AppRef>),
    None,
}

struct Entry {
    app: AppRef,
    names: Vec<String>,
}

pub struct Catalog(Vec<Entry>);

fn key(name: &str) -> String {
    words(name).concat()
}

impl Catalog {
    pub fn new(installed: Vec<AppRef>) -> Self {
        #[derive(serde::Deserialize)]
        struct File {
            aliases: BTreeMap<String, Vec<String>>,
        }
        let File { aliases } = toml::from_str(ALIASES).expect("aliases.toml is checked by a test");
        Self(
            installed
                .into_iter()
                .map(|app| {
                    let extra = aliases.get(&app.bundle_id).into_iter().flatten();
                    let names = std::iter::once(&app.name).chain(extra).map(|n| key(n)).collect();
                    Entry { app, names }
                })
                .collect(),
        )
    }

    pub fn len(&self) -> usize {
        self.0.len()
    }

    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    pub fn find(&self, spoken: &str) -> Match {
        let wanted = key(spoken);
        if wanted.is_empty() {
            return Match::None;
        }
        let exact: Vec<&Entry> = self.0.iter().filter(|e| e.names.contains(&wanted)).collect();
        match exact.as_slice() {
            [one] => return Match::Exact(one.app.clone()),
            [] => {}
            several => {
                return Match::Close(several.iter().take(2).map(|e| e.app.clone()).collect());
            }
        }

        let mut close: Vec<(f64, &Entry)> = self
            .0
            .iter()
            .map(|e| (e.names.iter().map(|n| likeness(&wanted, n)).fold(0.0, f64::max), e))
            .filter(|(score, _)| *score >= CLOSE)
            .collect();
        close.sort_by(|a, b| b.0.total_cmp(&a.0).then_with(|| a.1.app.name.cmp(&b.1.app.name)));
        // A runner-up is worth mentioning only if it is nearly as good.
        let best = close.first().map_or(0.0, |c| c.0);
        let apps: Vec<AppRef> = close
            .into_iter()
            .take_while(|(score, _)| best - score < 0.08)
            .take(2)
            .map(|(_, e)| e.app.clone())
            .collect();
        if apps.is_empty() { Match::None } else { Match::Close(apps) }
    }
}

fn likeness(wanted: &str, name: &str) -> f64 {
    let (w, n) = (wanted.chars().count(), name.chars().count());
    if w < 4 || n < 4 {
        return 0.0;
    }
    if name.contains(wanted) { 0.9 } else { strsim::normalized_levenshtein(wanted, name) }
}
