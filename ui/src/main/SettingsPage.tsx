import type { Motion } from "../core/generated/Motion";
import type { Theme } from "../core/generated/Theme";
import { useClient, useView } from "../core/react.tsx";
import { Choice } from "./Choice.tsx";

export function SettingsPage() {
  const { actions, shell } = useClient();
  const { settings } = useView();
  const taken = (key: string) => shell.unavailableKeys.includes(key) && " Taken by another app.";
  return (
    <>
      <h1>Settings</h1>
      <section>
        <h2>Appearance</h2>
        <Choice<Theme>
          legend="Theme"
          value={settings.theme}
          options={[["light", "Light"], ["dark", "Dark"], ["system", "Same as macOS"]]}
          onChange={(theme) => actions.changeSettings({ ...settings, theme })}
        />
        <Choice<Motion>
          legend="Motion"
          value={settings.motion}
          options={[["system", "Same as macOS"], ["full", "Full"], ["reduced", "Reduced"]]}
          onChange={(motion) => actions.changeSettings({ ...settings, motion })}
        />
      </section>
      <section>
        <h2>Shortcuts</h2>
        <dl className="facts">
          <dt>Hold to talk</dt><dd><kbd>{shell.talkKey}</kbd>{taken(shell.talkKey)}</dd>
          <dt>Stop everything</dt><dd><kbd>{shell.stopKey}</kbd>{taken(shell.stopKey)} Also in the menu bar.</dd>
        </dl>
        <p className="quiet">These can't be changed yet.</p>
      </section>
      <section>
        <h2>What it can reach</h2>
        <dl className="facts">
          <dt>Microphone</dt><dd>Only while you hold the talk key. Audio isn't saved and doesn't leave this Mac.</dd>
          <dt>Screen</dt><dd>No access.</dd>
          <dt>Actions</dt><dd>Opening installed apps, except password managers. Nothing else.</dd>
          <dt>Saved to disk</dt><dd>These settings, and how long each step took. No words.</dd>
        </dl>
      </section>
      <p className="label quiet">Version {shell.version}</p>
    </>
  );
}
