//! Turns a raw transcript into text worth pasting. It only removes hesitations and tidies spacing:
//! rewriting for tone or grammar needs a language model, which does not exist here yet.

const HESITATIONS: &[&str] = &["um", "umm", "uh", "uhh", "uhm", "erm", "hmm"];

pub fn tidy(raw: &str) -> String {
    let mut kept: Vec<&str> = Vec::new();
    for word in raw.split_whitespace() {
        let bare = word.trim_matches(|c: char| !c.is_alphanumeric()).to_lowercase();
        if !HESITATIONS.contains(&bare.as_str()) {
            kept.push(word);
        }
    }
    let text = kept.join(" ");
    let mut letters = text.chars();
    match letters.next() {
        Some(first) => first.to_uppercase().chain(letters).collect(),
        None => text,
    }
}

#[cfg(test)]
mod tests {
    use super::tidy;

    #[test]
    fn hesitations_go_and_everything_else_stays() {
        for (raw, tidied) in [
            ("um, we'll deliver  tomorrow", "We'll deliver tomorrow"),
            ("Send it, uh, to Asha.", "Send it, to Asha."),
            ("umbrella uh-huh", "Umbrella uh-huh"),
            ("कल मिलते हैं।", "कल मिलते हैं।"),
            (" um. ", ""),
        ] {
            assert_eq!(tidy(raw), tidied, "{raw}");
        }
    }
}
