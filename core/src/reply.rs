//! What the agent says. Each line exists in three languages, and success lines are built only from
//! a verified result.

use crate::intent::Language;
use crate::settings::ReplyLanguage;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Say {
    Opened(String),
    OpenedBehind(String),
    NotConfirmed(String),
    OpenFailed(String),
    DidYouMean(Vec<String>),
    WhichApp,
    UnknownApp(String),
    OnlyOpensApps,
    LeftClosed,
    BlockedApp(String),
    ActionsOff,
    NeedsApproval,
    /// So the user can hear the voice.
    Sample,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Line {
    pub shown: String,
    pub spoken: String,
    /// Which voice to use.
    pub hindi_voice: bool,
}

pub fn choose(setting: ReplyLanguage, heard: Language) -> Language {
    match setting {
        ReplyLanguage::Match => heard,
        ReplyLanguage::English => Language::English,
        ReplyLanguage::Hindi => Language::Hindi,
        ReplyLanguage::Hinglish => Language::Hinglish,
    }
}

pub fn line(say: &Say, language: Language) -> Line {
    let hindi = hindi(say);
    match language {
        Language::English => {
            let text = english(say);
            Line { spoken: text.clone(), shown: text, hindi_voice: false }
        }
        Language::Hindi => Line { spoken: hindi.clone(), shown: hindi, hindi_voice: true },
        // Shown in Latin letters, spoken from Devanagari so the voice pronounces it properly.
        Language::Hinglish => Line { shown: hinglish(say), spoken: hindi, hindi_voice: true },
    }
}

fn english(say: &Say) -> String {
    match say {
        Say::Opened(a) => format!("{a} is open."),
        Say::OpenedBehind(a) => format!("{a} is running, but it isn't in front."),
        Say::NotConfirmed(a) => format!("I asked {a} to open, but I can't confirm that it did."),
        Say::OpenFailed(a) => format!("{a} didn't open. Try again, or open it yourself."),
        Say::DidYouMean(a) => format!("Did you mean {}?", a.join(" or ")),
        Say::WhichApp => "Which app should I open?".into(),
        Say::UnknownApp(a) => format!("I can't find an app called {a}."),
        Say::OnlyOpensApps => "I can only open apps so far. Try: open Finder.".into(),
        Say::LeftClosed => "Okay, I won't open it.".into(),
        Say::BlockedApp(a) => format!("{a} is blocked, so I left it alone."),
        Say::ActionsOff => "Actions are turned off, so I didn't do anything.".into(),
        Say::NeedsApproval => "That needs approval, and I can't ask for it yet.".into(),
        Say::Sample => "This is how I sound.".into(),
    }
}

fn hinglish(say: &Say) -> String {
    match say {
        Say::Opened(a) => format!("{a} khul gaya."),
        Say::OpenedBehind(a) => format!("{a} chal raha hai, par saamne nahi hai."),
        Say::NotConfirmed(a) => format!("{a} ko kholne bola, par confirm nahi kar paaya."),
        Say::OpenFailed(a) => format!("{a} nahi khula. Dobara try karo, ya khud khol lo."),
        Say::DidYouMean(a) => format!("Kya aapka matlab {} tha?", a.join(" ya ")),
        Say::WhichApp => "Kaunsa app kholun?".into(),
        Say::UnknownApp(a) => format!("{a} naam ka app nahi mila."),
        Say::OnlyOpensApps => "Abhi main sirf apps khol sakta hoon. Jaise: Finder kholo.".into(),
        Say::LeftClosed => "Theek hai, nahi kholunga.".into(),
        Say::BlockedApp(a) => format!("{a} blocked hai, isliye nahi khola."),
        Say::ActionsOff => "Actions band hain, isliye kuch nahi kiya.".into(),
        Say::NeedsApproval => "Iske liye approval chahiye, jo main abhi nahi maang sakta.".into(),
        Say::Sample => "Meri awaaz aisi hai.".into(),
    }
}

fn hindi(say: &Say) -> String {
    match say {
        Say::Opened(a) => format!("{a} खुल गया।"),
        Say::OpenedBehind(a) => format!("{a} चल रहा है, पर सामने नहीं है।"),
        Say::NotConfirmed(a) => format!("{a} को खोलने के लिए कहा, पर पुष्टि नहीं कर पाया।"),
        Say::OpenFailed(a) => format!("{a} नहीं खुला। दोबारा कोशिश करें, या खुद खोल लें।"),
        Say::DidYouMean(a) => format!("क्या आपका मतलब {} था?", a.join(" या ")),
        Say::WhichApp => "कौन सा ऐप खोलूँ?".into(),
        Say::UnknownApp(a) => format!("{a} नाम का ऐप नहीं मिला।"),
        Say::OnlyOpensApps => "अभी मैं सिर्फ़ ऐप खोल सकता हूँ। जैसे: Finder खोलो।".into(),
        Say::LeftClosed => "ठीक है, नहीं खोलूँगा।".into(),
        Say::BlockedApp(a) => format!("{a} ब्लॉक है, इसलिए नहीं खोला।"),
        Say::ActionsOff => "एक्शन बंद हैं, इसलिए कुछ नहीं किया।".into(),
        Say::NeedsApproval => "इसके लिए मंज़ूरी चाहिए, जो मैं अभी नहीं माँग सकता।".into(),
        Say::Sample => "मेरी आवाज़ ऐसी है।".into(),
    }
}
