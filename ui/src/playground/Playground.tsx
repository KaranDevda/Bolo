import { useCallback, useEffect, useMemo, useRef, useState } from "react";
import { CodeCard, EventCard, FileCard, MessageCard, ResearchCard } from "../cards/cards.tsx";
import { Companion } from "../companion/Companion.tsx";
import { word } from "../companion/words.ts";
import type { Client } from "../core/client.ts";
import { Core, useView } from "../core/react.tsx";
import { type Scene, simulatedClient } from "./simulated.ts";
import { useMicrophone } from "./useMicrophone.ts";
import "./playground.css";

const scenes = [...Object.keys(word), "done", "dictated"] as Scene[];
const title = (s: Scene) => s.replace("_", " ");

/** Every state of the real companion, fed by a made-up core. */
export default function Playground({ reduced }: { reduced: boolean }) {
  const [level, setLevel] = useState(0.08);
  const [open, setOpen] = useState(false);
  const [docked, setDocked] = useState(true);
  return (
    <>
      <header>
        <h1>Playground</h1>
        <p className="quiet">The real interface, fed by a made-up core. Hold to talk, switch modes, open and close it: every control works, and nothing leaves this page.</p>
      </header>
      <Stage reduced={reduced} level={level} docked={docked} />
      <section className="sheet controls">
        <label className="field">
          <span className="label">Simulated sound level</span>
          <input type="range" min={0} max={0.3} step={0.005} value={level} onChange={(e) => setLevel(+e.target.value)} />
        </label>
        <button type="button" aria-pressed={open} onClick={() => setOpen(!open)}>{open ? "Collapse all" : "Expand all"}</button>
        <button type="button" aria-pressed={!docked} onClick={() => setDocked(!docked)}>{docked ? "Let it float" : "Hang it from the menu bar"}</button>
      </section>
      <h2 className="wide">Every state</h2>
      <div className="states">
        {scenes.map((s) => <Sample key={`${s}${open}`} scene={s} level={level} open={open} docked={docked} reduced={reduced} />)}
      </div>
      <Cards />
    </>
  );
}

/** Feeds a level that repeats exactly, so it cannot be mistaken for a voice. */
function useHum(client: Client, level: number, off = false) {
  useEffect(() => {
    if (off) return;
    let n = 0;
    const timer = setInterval(() => {
      const value = level * (0.55 + 0.45 * Math.sin(n++ * 0.9));
      client.receive({ type: "level", source: "user", value });
      client.receive({ type: "level", source: "agent", value });
    }, 33);
    return () => clearInterval(timer);
  }, [client, level, off]);
}

const Desktop = ({ children }: { children: React.ReactNode }) => (
  <div className="desktop"><div className="menubar" aria-hidden="true" />{children}</div>
);

/** One live companion on a pretend desktop. */
function Stage({ reduced, level, docked }: { reduced: boolean; level: number; docked: boolean }) {
  const client = useMemo(() => simulatedClient("idle"), []);
  const [wanted, setWanted] = useState(false);
  const [refused, setRefused] = useState(false);
  const fail = useCallback(() => {
    setRefused(true);
    setWanted(false);
  }, []);
  const feed = useCallback((value: number) => client.receive({ type: "level", source: "user", value }), [client]);
  const live = useMicrophone(wanted, feed, fail);
  useHum(client, level, live);
  return (
    <section className="try" aria-label="Try it">
      <Desktop><Core value={client}><Companion reduced={reduced} docked={docked} startOpen /></Core></Desktop>
      <div className="row">
        <button
          type="button"
          aria-pressed={wanted}
          onClick={() => {
            setRefused(false);
            setWanted(!wanted);
          }}
        >
          {wanted ? "Turn my microphone off" : "Move the line with my microphone"}
        </button>
        <p className="quiet" role="status">
          {refused ? "The browser didn't allow the microphone." : live ? "Your microphone is on for the line only. Nothing is recorded or written down." : "Hold to talk to see it listen."}
        </p>
      </div>
      <Core value={client}><Now /></Core>
    </section>
  );
}
const Now = () => <p className="sr">Live sample is {title(useView().state)}</p>;

interface SampleProps { scene: Scene; level: number; open: boolean; docked: boolean; reduced: boolean }

export function Sample({ scene, level, open, docked, reduced }: SampleProps) {
  const client = useMemo(() => simulatedClient(scene), [scene]);
  useHum(client, level);
  const approval = useMemo(
    () =>
      scene === "needs_approval"
        ? { action: 'Send to Asha Rao in WhatsApp: "Running 10 minutes late"', clickOnly: false, expiresAt: Date.now() + 60_000 }
        : undefined,
    [scene],
  );
  return (
    <figure data-sample={scene}>
      <Desktop>
        <Core value={client}>
          <Companion reduced={reduced} startOpen={open} docked={docked} fresh={scene === "done"} approval={approval} />
        </Core>
      </Desktop>
      <figcaption className="label">{title(scene)}</figcaption>
    </figure>
  );
}

function Cards() {
  const [last, setLast] = useState("");
  const [gone, setGone] = useState(false);
  const note = useRef<HTMLParagraphElement>(null);
  const tell = (what: string) => setLast(`Simulated: ${what}`);
  return (
    <>
      <h2 className="wide">Result cards</h2>
      <p ref={note} className="wide quiet" role="status">{last || "Made-up results. Buttons report here what the real card would have asked for."}</p>
      <div className="gallery">
        {!gone ? (
          <MessageCard
            message={{ app: "Mail", to: "maya@example.com", subject: "Delivery tomorrow", body: "Hi Maya,\n\nThe build is ready. We will deliver it tomorrow morning." }}
            onSend={(m) => tell(`send “${m.subject}” to ${m.to}. Nothing was sent.`)}
            onDiscard={() => setGone(true)}
          />
        ) : (
          <button type="button" onClick={() => setGone(false)}>Bring the email back</button>
        )}
        <MessageCard
          message={{ app: "WhatsApp", to: "Asha Rao", body: "Running 10 minutes late, sorry!" }}
          onSend={(m) => tell(`send “${m.body}” to ${m.to}. Nothing was sent.`)}
          onDiscard={() => tell("discard the draft to Asha Rao.")}
        />
        <EventCard
          event={{ title: "Design review", date: "2027-01-05", start: "15:30", minutes: 45, people: ["Asha", "Ravi"] }}
          onSave={(e) => tell(`save “${e.title}” on ${e.date} at ${e.start}.`)}
        />
        <FileCard
          file={{ name: "Invoice 2026-12.pdf", type: "PDF document", folder: "Downloads, Invoices" }}
          onOpen={() => tell("open Invoice 2026-12.pdf.")}
          onReveal={() => tell("show Invoice 2026-12.pdf in its folder.")}
        />
        <ResearchCard
          research={{
            query: "Turn detection for Hindi",
            summary: "Short pauses inside numbers are often mistaken for the end of a sentence.",
            sources: [{ title: "A made-up survey", site: "example.org" }, { title: "A made-up benchmark", site: "example.com" }],
          }}
          onOpen={(site) => tell(`open ${site}.`)}
        />
        <CodeCard
          change={{ project: "sample-app", file: "src/greet.ts", passed: 12, failed: 0, diff: [" export const greet = (name: string) =>", "-  `Hi ${name}`;", "+  `Namaste, ${name}`;"] }}
          onApply={() => tell("apply one change to src/greet.ts.")}
        />
      </div>
    </>
  );
}
