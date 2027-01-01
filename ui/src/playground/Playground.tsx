import { useEffect, useMemo, useState } from "react";
import { Companion } from "../companion/Companion.tsx";
import { word } from "../companion/words.ts";
import type { SessionState } from "../core/generated/SessionState";
import { Core } from "../core/react.tsx";
import { simulatedClient } from "./simulated.ts";
import "./playground.css";

const states = Object.keys(word) as SessionState[];

/** Every state of the real companion, fed by a made-up core. */
export default function Playground({ reduced }: { reduced: boolean }) {
  const [level, setLevel] = useState(0.08);
  const [open, setOpen] = useState(false);
  const [backdrop, setBackdrop] = useState("plain");
  return (
    <>
      <h1>Playground</h1>
      <p className="banner" role="note">Everything on this page is simulated, including the sound level.</p>
      <div className="fields">
        <label className="field">
          <span className="label">Simulated sound level</span>
          <input type="range" min={0} max={0.3} step={0.005} value={level} onChange={(e) => setLevel(+e.target.value)} />
        </label>
        <label className="field">
          <span className="label">Backdrop</span>
          <select value={backdrop} onChange={(e) => setBackdrop(e.target.value)}>
            <option value="plain">Plain</option><option value="bright">Bright app</option><option value="dim">Dark app</option>
          </select>
        </label>
        <button type="button" aria-pressed={open} onClick={() => setOpen(!open)}>{open ? "Collapse all" : "Expand all"}</button>
      </div>
      <div className="states" data-backdrop={backdrop}>
        {states.map((s) => <Sample key={`${s}${open}`} state={s} level={level} open={open} reduced={reduced} />)}
      </div>
    </>
  );
}

interface SampleProps { state: SessionState; level: number; open: boolean; reduced: boolean }

export function Sample({ state, level, open, reduced }: SampleProps) {
  const client = useMemo(() => simulatedClient(state), [state]);
  useEffect(() => {
    let n = 0;
    const timer = setInterval(() => {
      // Repeats exactly, so it cannot be mistaken for a voice.
      const value = level * (0.55 + 0.45 * Math.sin(n++ * 0.9));
      client.receive({ type: "level", source: state === "speaking" ? "agent" : "user", value });
    }, 33);
    return () => clearInterval(timer);
  }, [client, level, state]);
  const approval = useMemo(
    () =>
      state === "needs_approval"
        ? { action: 'Send to Asha Rao in WhatsApp: "Running 10 minutes late"', clickOnly: false, expiresAt: Date.now() + 60_000 }
        : undefined,
    [state],
  );
  return (
    <figure data-sample={state}>
      <Core value={client}><Companion reduced={reduced} startOpen={open} approval={approval} /></Core>
      <figcaption className="label">{state.replace("_", " ")}</figcaption>
    </figure>
  );
}
