import type { DictationLanguage } from "../core/generated/DictationLanguage";
import type { Motion } from "../core/generated/Motion";
import type { ReplyLanguage } from "../core/generated/ReplyLanguage";
import type { Settings } from "../core/generated/Settings";
import type { Theme } from "../core/generated/Theme";
import { ModeSwitch } from "../companion/ModeSwitch.tsx";
import { useClient, useView } from "../core/react.tsx";
import { Choice } from "./Choice.tsx";

function useSettings() {
  const { actions } = useClient();
  const { settings } = useView();
  return [settings, (part: Partial<Settings>) => actions.changeSettings({ ...settings, ...part })] as const;
}

export function DictationLanguageChoice() {
  const [settings, change] = useSettings();
  return (
    <Choice<DictationLanguage>
      legend="Write dictation in"
      value={settings.dictation_language}
      options={[["english", "English"], ["hindi", "हिन्दी"]]}
      onChange={(dictation_language) => change({ dictation_language })}
    />
  );
}

export function Personal() {
  const [settings, change] = useSettings();
  return (
    <>
      <header>
        <h1>Personal</h1>
        <p className="quiet">How it talks, writes and looks.</p>
      </header>
      <section className="sheet">
        <h2>Talking</h2>
        <div className="heading">
          <p>Holding the talk key starts</p>
          <ModeSwitch />
        </div>
        <Choice<ReplyLanguage>
          legend="Answer in"
          value={settings.reply_language}
          options={[["match", "The language I used"], ["english", "English"], ["hindi", "हिन्दी"], ["hinglish", "Hinglish"]]}
          onChange={(reply_language) => change({ reply_language })}
        />
        <DictationLanguageChoice />
        <p className="quiet">Dictation removes “um” and “uh”. It doesn't rewrite your words, because that needs a language model.</p>
      </section>
      <section className="sheet">
        <h2>Look</h2>
        <Choice<Theme>
          legend="Theme"
          value={settings.theme}
          options={[["light", "Light"], ["dark", "Dark"], ["system", "Same as macOS"]]}
          onChange={(theme) => change({ theme })}
        />
        <Choice<Motion>
          legend="Motion"
          value={settings.motion}
          options={[["system", "Same as macOS"], ["full", "Full"], ["reduced", "Reduced"]]}
          onChange={(motion) => change({ motion })}
        />
      </section>
    </>
  );
}
