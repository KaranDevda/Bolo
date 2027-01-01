import { useClient, useView } from "../core/react.tsx";

export function SettingsPage() {
  const { actions, shell } = useClient();
  const { settings, speech } = useView();
  const taken = (key: string) => shell.unavailableKeys.includes(key) && " Taken by another app.";
  const local = speech.phase === "ready" && speech.stt.local && speech.tts.local;
  return (
    <>
      <h1>Settings</h1>
      <section className="sheet">
        <h2>Shortcuts</h2>
        <dl className="facts">
          <dt>Hold to talk</dt><dd><kbd>{shell.talkKey}</kbd>{taken(shell.talkKey)}</dd>
          <dt>Stop everything</dt><dd><kbd>{shell.stopKey}</kbd>{taken(shell.stopKey)} Also in the menu bar.</dd>
          <dt>Switch mode</dt><dd><kbd>{shell.modeKey}</kbd>{taken(shell.modeKey)}</dd>
        </dl>
        <p className="quiet">These can't be changed yet.</p>
      </section>
      <section className="sheet">
        <h2>What it can reach</h2>
        <dl className="facts">
          <dt>Microphone</dt>
          <dd>
            Only while you hold the talk key.{" "}
            <button type="button" onClick={actions.openMicrophoneSettings}>Open macOS permission</button>
          </dd>
          <dt>Screen</dt><dd>No access. It hasn't asked for any.</dd>
          <dt>Mouse and keyboard</dt><dd>No access. It hasn't asked for any.</dd>
          <dt>Actions</dt><dd>Opening installed apps, except password managers and the ones you turn off in Apps.</dd>
          <dt>Clipboard</dt><dd>Only when you press Copy.</dd>
        </dl>
      </section>
      <section className="sheet">
        <h2>Your data</h2>
        <dl className="facts">
          <dt>Speech</dt>
          <dd>
            {speech.phase !== "ready"
              ? "Not connected right now."
              : local ? "Processed on this Mac. Nothing is sent anywhere, so there are no API keys to manage."
              : "Sent to the speech provider named in Voice Studio."}
          </dd>
          <dt>Audio</dt><dd>Never saved.</dd>
          <dt>Your words</dt><dd>In memory until you quit.</dd>
          <dt>Saved to disk</dt><dd>These settings, and how long each step took. No words.</dd>
        </dl>
      </section>
      <div className="heading">
        <p className="label quiet">Version {shell.version}</p>
        {settings.welcomed && (
          <button type="button" className="plain" onClick={() => actions.changeSettings({ ...settings, welcomed: false })}>
            Show first steps on Home
          </button>
        )}
      </div>
    </>
  );
}
