import { useEffect, useRef, useState } from "react";
import { useClient, useView } from "../core/react.tsx";
import { busy, type View } from "../core/store.ts";
import { Icon } from "../design/Icon.tsx";
import { Line } from "../line/Line.tsx";
import { ApprovalCard, type Approval } from "./ApprovalCard.tsx";
import { CopyButton } from "./CopyButton.tsx";
import { Exchange } from "./Exchange.tsx";
import { ModeSwitch } from "./ModeSwitch.tsx";
import { TalkButton } from "./TalkButton.tsx";
import { canStop, caption, dictating, heading, verified, word } from "./words.ts";
import "./companion.css";

/** How long a result stays before the capsule shrinks again. */
const LINGER = 6000;
const RECENT = 4;

interface Props {
  reduced: boolean;
  startOpen?: boolean;
  /** Hanging from the menu bar, or floating where the user dragged it. */
  docked?: boolean;
  /** Starts as if a turn has just ended. */
  fresh?: boolean;
  /** Only the Playground can supply one until multi-step tasks exist. */
  approval?: Approval;
}

/** True for a moment after a turn ends, so that its result can be read. */
function useLinger(view: View, fresh: boolean) {
  const [lingering, setLingering] = useState(fresh);
  const was = useRef(view.state);
  useEffect(() => {
    const ended = busy(was.current) && view.state === "idle";
    was.current = view.state;
    if (view.state !== "idle") setLingering(false);
    if (!ended) return;
    setLingering(true);
    const timer = setTimeout(() => setLingering(false), LINGER);
    return () => clearTimeout(timer);
  }, [view.state]);
  return lingering;
}

/** The plate behind the content grows and shrinks to fit it. The content itself never stretches. */
function usePlate(reduced: boolean) {
  const body = useRef<HTMLElement>(null);
  const plate = useRef<HTMLSpanElement>(null);
  useEffect(() => {
    let old: { width: string; height: string } | null = null;
    const watch = new ResizeObserver(([entry]) => {
      const box = entry?.borderBoxSize[0];
      if (!box) return;
      const next = { width: `${box.inlineSize}px`, height: `${box.blockSize}px` };
      if (old && !reduced) plate.current?.animate([old, next], { duration: 340, easing: "cubic-bezier(0.3, 1.2, 0.4, 1)" });
      old = next;
    });
    watch.observe(body.current!, { box: "border-box" });
    return () => watch.disconnect();
  }, [reduced]);
  return { body, plate };
}

export function Companion({ reduced, startOpen = false, docked = true, fresh = false, approval }: Props) {
  const { actions, shell, simulated } = useClient();
  const view = useView();
  const { settings } = view;
  const [wantOpen, setOpen] = useState(startOpen);
  const [putAway, setPutAway] = useState<number | null>(null);
  const lingering = useLinger(view, fresh);
  const { body, plate } = usePlate(reduced);

  const dictation = view.state === "idle" && putAway !== view.turn ? view.dictation : null;
  // Neither a question, a fix nor words waiting to be copied may hide inside a small capsule.
  const forced = approval !== undefined || view.problem !== null || dictation !== null;
  const open = wantOpen || forced;
  const small = !open && view.state === "idle" && !lingering && view.speech.phase !== "lost";
  const mode = dictating(view) ? "Dictation" : "Agent";
  // The panel below already has the message and the hint, so the capsule does not repeat them.
  const plain = open && view.state === "idle" && !view.notice && !view.reply;
  const [over, text] =
    view.state === "problem" ? [word.problem, heading(view)]
    : dictation ? [mode, "Ready to paste"]
    : plain ? [mode, heading(view)]
    : [heading(view), caption(view, shell.talkKey)];
  const urgent = view.state === "problem" || view.state === "needs_approval";
  const done = view.state === "idle" && lingering && verified(view);
  const steps = view.task?.steps ?? [];

  return (
    <article
      ref={body}
      className="companion"
      data-state={view.state}
      data-open={open}
      data-small={small}
      data-docked={docked}
      aria-label="Companion"
    >
      <span ref={plate} className="plate" aria-hidden="true" />
      <p className="sr" role="status" aria-live={urgent ? "assertive" : "polite"}>
        {heading(view)}{urgent ? `. ${caption(view, shell.talkKey)}` : ""}
      </p>

      <div className="capsule" data-tauri-drag-region="deep">
        <Line
          state={view.state}
          steps={steps}
          reduced={reduced}
          width={small ? 30 : 68}
          height={small ? 22 : 40}
          strokes={small ? 7 : 15}
        />
        {small ? (
          <p className="label">{heading(view)}</p>
        ) : (
          <div className="caption" key={view.state}>
            <p className="label quiet">
              {done ? <span className="tag" data-tone="good"><Icon name="check" />Checked</span> : over}
            </p>
            <p className="text" title={text}>{text}</p>
          </div>
        )}
        {view.state === "speaking" && (
          <button
            type="button"
            className="plain round"
            aria-pressed={settings.mute_replies}
            aria-label="Mute replies from now on"
            title="Mute replies from now on"
            onClick={() => actions.changeSettings({ ...settings, mute_replies: !settings.mute_replies })}
          >
            <Icon name={settings.mute_replies ? "muted" : "sound"} />
          </button>
        )}
        {canStop(view) && (
          <button type="button" className="stop" title={shell.stopKey} onClick={actions.stop}>
            <Icon name="stop" />Stop
          </button>
        )}
        {!forced && (
          <button
            type="button"
            className="plain round chevron"
            aria-expanded={open}
            aria-label={open ? "Show less" : "Show more"}
            onClick={() => setOpen(!open)}
          >
            <Icon name="chevron" />
          </button>
        )}
      </div>

      {view.state === "acting" && view.task && !open && (
        <ol className="progress" aria-label={`${view.task.title}, step by step`}>
          {steps.map((s) => <li key={s.label} data-status={s.status}><span className="sr">{s.label}</span></li>)}
        </ol>
      )}

      {open && (
        <div className="panel arrive">
          {simulated && <p className="tag simulated">Simulated</p>}
          {!forced && <ModeSwitch />}
          {view.problem && (
            <div className="problem">
              <p>{view.problem.message}</p>
              <p className="quiet">{view.problem.fix}</p>
              <div className="row">
                <button type="button" onClick={actions.dismiss}>Dismiss</button>
                {view.problem.code === "mic_silent" && (
                  <button type="button" className="primary" onClick={actions.openMicrophoneSettings}>
                    Open settings
                  </button>
                )}
              </div>
            </div>
          )}
          {approval && (
            <ApprovalCard approval={approval} onApprove={actions.dismiss} onDecline={actions.stop} />
          )}
          {dictation && (
            <section className="taken" aria-label="Your dictation">
              <p className="words">{dictation}</p>
              <p className="label quiet">Copy it, then press Command V where you want it.</p>
              <div className="row">
                <button type="button" className="plain" onClick={() => setPutAway(view.turn)}>Close</button>
                <button type="button" onClick={actions.showMain}><Icon name="pencil" />Edit</button>
                <CopyButton text={dictation} />
              </div>
            </section>
          )}
          {!forced && view.history.length > 0 && (
            <ol className="timeline">
              {view.history.slice(-RECENT).map((t) => <Exchange key={t.turn} turn={t} />)}
            </ol>
          )}
          {!forced && view.history.length === 0 && (
            <p className="quiet">
              {dictating(view)
                ? `Hold ${shell.talkKey} and talk. Your words are written down, never acted on.`
                : `Hold ${shell.talkKey} and say “Open Finder”.`}
            </p>
          )}
          <div className="foot">
            <p className="label quiet sees">
              <Icon name="unseen" />No screen access. Listens only while you hold.
            </p>
            {!forced && (
              <div className="row">
                <button type="button" className="plain" onClick={actions.showMain}>Type instead</button>
                <TalkButton />
              </div>
            )}
          </div>
        </div>
      )}
    </article>
  );
}
