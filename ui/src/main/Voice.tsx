import { useEffect, useState } from "react";
import { TalkButton } from "../companion/TalkButton.tsx";
import type { AudioDevice } from "../core/generated/AudioDevice";
import type { AudioDevices } from "../core/generated/AudioDevices";
import type { ProviderInfo } from "../core/generated/ProviderInfo";
import type { ReplyLanguage } from "../core/generated/ReplyLanguage";
import { useClient, useView } from "../core/react.tsx";
import { Line } from "../line/Line.tsx";
import { Choice } from "./Choice.tsx";
import { stages, summarise } from "./latency.ts";

const ms = (v: number | null) => (v === null ? "–" : `${Math.round(v)} ms`);
const describe = (p: ProviderInfo) => `${p.provider}, ${p.model}. ${p.local ? "Runs on this Mac" : "Sends audio to the provider"}.`;

export function Voice({ reduced }: { reduced: boolean }) {
  const { actions } = useClient();
  const { settings, speech, state, timings } = useView();
  const [devices, setDevices] = useState<AudioDevices | null>(null);
  const look = () => void actions.devices().then(setDevices);
  useEffect(look, [actions]);
  const change = (part: Partial<typeof settings>) => actions.changeSettings({ ...settings, ...part });

  return (
    <>
      <h1>Voice</h1>
      <section>
        <h2>Devices</h2>
        <div className="fields">
          <Device label="Microphone" list={devices?.inputs} value={settings.input_device}
            onChange={(input_device) => change({ input_device })} />
          <Device label="Speaker" list={devices?.outputs} value={settings.output_device}
            onChange={(output_device) => change({ output_device })} />
          <button type="button" onClick={look}>Look again</button>
        </div>
        <div className="meter">
          <Line state={state === "listening" ? "listening" : "idle"} reduced={reduced} width={300} height={64} strokes={21} />
          <TalkButton label="Hold to test the microphone" />
        </div>
        <p className="quiet">The line moves only with sound from the microphone. A test is a normal turn, so what you say is acted on.</p>
      </section>

      <section>
        <h2>Replies</h2>
        <Choice<ReplyLanguage>
          legend="Answer in"
          value={settings.reply_language}
          options={[["match", "The language I used"], ["english", "English"], ["hindi", "हिन्दी"], ["hinglish", "Hinglish"]]}
          onChange={(reply_language) => change({ reply_language })}
        />
      </section>

      <section>
        <h2>Speech engine</h2>
        {speech.phase === "ready" ? (
          <dl className="facts">
            <dt>Listening</dt><dd>{describe(speech.stt)}</dd>
            <dt>Speaking</dt><dd>{describe(speech.tts)}</dd>
          </dl>
        ) : (
          <p>{speech.phase === "starting" ? "Still starting. The first launch can take a minute." : speech.detail}</p>
        )}
      </section>

      <section>
        <h2>How fast it is</h2>
        <div className="scroll">
          <table>
            <thead>
              <tr><th scope="col">Stage</th><th scope="col">Typical</th><th scope="col">Slow (p95)</th><th scope="col">Goal</th><th scope="col">Turns</th></tr>
            </thead>
            <tbody>
              {stages.map((s) => {
                const r = summarise(timings, s);
                return (
                  <tr key={s.name}>
                    <th scope="row">{s.name}</th><td>{ms(r.median)}</td><td>{ms(r.p95)}</td><td>{s.target ?? ""}</td><td>{r.n}</td>
                  </tr>
                );
              })}
            </tbody>
          </table>
        </div>
        <p className="quiet">Measured on this Mac since the app started, up to the last 50 turns.</p>
      </section>
    </>
  );
}

interface DeviceProps {
  label: string;
  list: AudioDevice[] | undefined;
  value: string | null;
  onChange(id: string | null): void;
}

function Device({ label, list, value, onChange }: DeviceProps) {
  const missing = value !== null && list !== undefined && !list.some((d) => d.id === value);
  const standard = list?.find((d) => d.is_default)?.name;
  return (
    <label className="field">
      <span className="label">{label}</span>
      <select value={value ?? ""} disabled={!list} onChange={(e) => onChange(e.target.value || null)}>
        <option value="">{standard ? `System default (${standard})` : "System default"}</option>
        {missing && <option value={value}>Chosen device, not connected</option>}
        {list?.map((d) => <option key={d.id} value={d.id}>{d.name}</option>)}
      </select>
      {missing && <span className="label quiet">Using the system default until it's back.</span>}
      {list?.length === 0 && <span className="label quiet">None found.</span>}
    </label>
  );
}
