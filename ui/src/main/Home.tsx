import { type FormEvent, useLayoutEffect, useRef, useState } from "react";
import { CopyButton } from "../companion/CopyButton.tsx";
import { Exchange } from "../companion/Exchange.tsx";
import { ModeSwitch } from "../companion/ModeSwitch.tsx";
import { TalkButton } from "../companion/TalkButton.tsx";
import { canStop, caption, dictating, heading, verified } from "../companion/words.ts";
import { useClient, useView } from "../core/react.tsx";
import { Icon } from "../design/Icon.tsx";
import { Line } from "../line/Line.tsx";
import { DictationLanguageChoice } from "./Personal.tsx";

const starters = ["Open Finder", "Notes kholo", "कैलकुलेटर खोलो"];
const RECENT = 3;

export function Home({ reduced, go }: { reduced: boolean; go(page: string): void }) {
  const { actions, shell } = useClient();
  const view = useView();
  const { settings } = view;
  const stage = useRef<HTMLElement>(null);
  const [room, setRoom] = useState(560);
  // Drawn to fit rather than scaled, which would squash the strokes.
  useLayoutEffect(() => {
    const element = stage.current!;
    const measure = () => setRoom(Math.min(560, element.clientWidth));
    // At once, so the first thing painted already fits.
    measure();
    const fit = new ResizeObserver(measure);
    fit.observe(element);
    return () => fit.disconnect();
  }, []);

  const writing = dictating(view);
  const earlier = view.history.filter((t) => t.turn !== view.turn).slice(-RECENT).reverse();
  const now = view.history.find((t) => t.turn === view.turn && !t.dictation);
  const quiet = view.state === "idle" && !view.transcript && !view.notice && view.speech.phase === "ready";
  const title = quiet
    ? writing ? "Say it. Paste it." : "What should we open?"
    : view.state === "idle" && view.dictation ? "Ready to paste" : caption(view, shell.talkKey);

  return (
    <>
      <section ref={stage} className="stage" aria-label="Now" data-state={view.state}>
        <ModeSwitch />
        <Line hero state={view.state} steps={view.task?.steps} reduced={reduced} width={room} height={112} strokes={35} />
        <p className="label quiet state" data-phase={view.speech.phase}>{heading(view)}</p>
        <h1 className="words">{title}</h1>
        {view.problem && <p>{view.problem.fix}</p>}
        <div className="row">
          <TalkButton />
          {canStop(view) && (
            <button type="button" className="stop" onClick={actions.stop}><Icon name="stop" />Stop</button>
          )}
          {view.problem?.code === "mic_silent" && (
            <button type="button" onClick={actions.openMicrophoneSettings}>Open microphone settings</button>
          )}
          {view.problem && <button type="button" onClick={actions.dismiss}>Dismiss</button>}
        </div>
        {writing ? <DictationLanguageChoice /> : <Ask />}
        <p className="quiet keys">
          <span><kbd>{shell.talkKey}</kbd> hold anywhere to talk</span>
          <span><kbd>{shell.stopKey}</kbd> stop</span>
          <span><kbd>{shell.modeKey}</kbd> switch mode</span>
        </p>
        {shell.unavailableKeys.length > 0 && (
          <p className="problem">
            {shell.unavailableKeys.join(" and ")} is taken by another app, so it won't work here. Quit
            that app and restart, or use the buttons.
          </p>
        )}
      </section>

      {view.dictation && view.state === "idle" && <Draft key={view.turn} text={view.dictation} />}
      {now && view.settled && !writing && (
        <section className="sheet arrive" aria-label="This turn"><ol className="timeline"><Exchange turn={now} /></ol></section>
      )}
      {!settings.welcomed && <Welcome />}

      {!writing && !now && (
        <section>
          <h2>Try one</h2>
          <div className="row">
            {starters.map((say) => (
              <button key={say} type="button" onClick={() => actions.ask(say)}>{say}</button>
            ))}
          </div>
          <p className="quiet">Agent mode can open apps so far, and it asks when a name isn't clear.</p>
        </section>
      )}

      {earlier.length > 0 && (
        <section>
          <div className="heading">
            <h2>Recent</h2>
            <button type="button" className="plain" onClick={() => go("History")}>See all</button>
          </div>
          <ol className="timeline sheet">{earlier.map((t) => <Exchange key={t.turn} turn={t} />)}</ol>
        </section>
      )}
    </>
  );
}

/** Typing takes the same path as speaking, so the same rules apply. */
function Ask() {
  const { actions } = useClient();
  const [text, setText] = useState("");
  const send = (e: FormEvent) => {
    e.preventDefault();
    if (!text.trim()) return;
    actions.ask(text);
    setText("");
  };
  return (
    <form className="ask" onSubmit={send}>
      <input
        type="text"
        aria-label="Type a request"
        placeholder="Or type it, like “open Notes”"
        maxLength={300}
        value={text}
        onChange={(e) => setText(e.target.value)}
      />
      <button type="submit" className="round primary" aria-label="Send" disabled={!text.trim()}><Icon name="send" /></button>
    </form>
  );
}

function Draft({ text }: { text: string }) {
  const [draft, setDraft] = useState(text);
  return (
    <section className="sheet draft arrive" aria-label="Your dictation">
      <textarea aria-label="Dictated text" rows={4} value={draft} onChange={(e) => setDraft(e.target.value)} />
      <div className="heading">
        <p className="label quiet">Copy it, then press Command V where you want it.</p>
        <CopyButton text={draft} />
      </div>
    </section>
  );
}

/** Each step ticks itself when it has really happened. */
function Welcome() {
  const { actions, shell } = useClient();
  const view = useView();
  const heard = view.timings.some((t) => t.marks.first_partial !== undefined || t.marks.final_text !== undefined);
  const opened = verified(view) || view.history.some((t) => t.task?.steps.every((s) => s.status === "done"));
  const steps: [done: boolean, title: string, detail: string][] = [
    [view.speech.phase === "ready", "Speech is ready", "It runs on this Mac. The first start can take a minute."],
    [heard, "It can hear you", `Hold ${shell.talkKey}, say a few words, and let go. Allow the microphone if macOS asks.`],
    [opened, "It opened something", "Say “Open Finder”, “Finder kholo” or “फाइंडर खोलो”."],
  ];
  const finished = steps.every(([done]) => done);
  return (
    <section className="sheet welcome">
      <div className="heading">
        <h2>{finished ? "You're set" : "First steps"}</h2>
        <button type="button" className="plain" onClick={() => actions.changeSettings({ ...view.settings, welcomed: true })}>
          {finished ? "Done" : "Skip"}
        </button>
      </div>
      <ol>
        {steps.map(([done, title, detail], i) => (
          <li key={title} data-done={done}>
            <span className="tick">{done ? <Icon name="check" /> : i + 1}</span>
            <div>
              <h3>{title}{done && <span className="sr">, done</span>}</h3>
              <p className="quiet">{detail}</p>
            </div>
          </li>
        ))}
      </ol>
    </section>
  );
}
