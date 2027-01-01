//! Says what the agent would understand from each clip, for the voice benchmark in `evals/voice`.
//! Reads `{"apps": {bundle_id: name}, "clips": [[{"lang", "text"}]]}` and prints one label a clip.
//! It acts on nothing.

use bolo_core::apps::Catalog;
use bolo_core::intent::{Intent, Reading, interpret};
use bolo_policy::AppRef;
use std::collections::BTreeMap;

#[derive(serde::Deserialize)]
struct Heard {
    lang: String,
    text: String,
}

#[derive(serde::Deserialize)]
struct Input {
    apps: BTreeMap<String, String>,
    clips: Vec<Vec<Heard>>,
}

fn catalog(apps: BTreeMap<String, String>) -> Catalog {
    Catalog::new(apps.into_iter().map(|(bundle_id, name)| AppRef { bundle_id, name }).collect())
}

fn label(readings: Vec<Heard>, catalog: &Catalog) -> String {
    let readings: Vec<Reading> =
        readings.into_iter().map(|r| Reading { hindi: r.lang == "hi", text: r.text }).collect();
    match interpret(&readings, catalog).0 {
        Intent::Open(app) => format!("open:{}", app.name),
        Intent::Unsure(apps) => {
            let names: Vec<String> = apps.into_iter().map(|a| a.name).collect();
            format!("ask:{}", names.join("|"))
        }
        Intent::UnknownApp(_) => "unknown_app".into(),
        Intent::OpenWhat => "open_what".into(),
        Intent::DoNot => "do_not".into(),
        Intent::Stop => "stop".into(),
        Intent::Yes => "yes".into(),
        Intent::No => "no".into(),
        Intent::Other => "other".into(),
    }
}

fn main() {
    let input: Input = serde_json::from_reader(std::io::stdin()).expect("benchmark JSON on stdin");
    let catalog = catalog(input.apps);
    let labels: Vec<String> = input.clips.into_iter().map(|c| label(c, &catalog)).collect();
    println!("{}", serde_json::to_string(&labels).expect("strings"));
}

#[cfg(test)]
mod tests {
    use super::*;

    /// If a perfectly heard line is misunderstood, the benchmark would blame the provider for it.
    #[test]
    fn every_line_of_the_recording_script_is_understood_when_heard_perfectly() {
        #[derive(serde::Deserialize)]
        struct Script {
            apps: BTreeMap<String, String>,
            #[serde(flatten)]
            groups: BTreeMap<String, BTreeMap<String, (String, String)>>,
        }
        let script: Script =
            toml::from_str(include_str!("../../evals/voice/prompts.toml")).unwrap();
        let catalog = catalog(script.apps);
        let mut wrong = Vec::new();
        for (group, lines) in script.groups {
            let lang = if group == "hindi" { "hi" } else { "en" };
            for (id, (text, expected)) in lines {
                let got = label(vec![Heard { lang: lang.into(), text: text.clone() }], &catalog);
                if got != expected {
                    wrong.push(format!("{id} {text:?}: expected {expected}, got {got}"));
                }
            }
        }
        assert!(wrong.is_empty(), "\n{}", wrong.join("\n"));
    }
}
