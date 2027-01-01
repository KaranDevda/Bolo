import { useState } from "react";
import { useClient, useView } from "../core/react.tsx";
import { Line } from "../line/Line.tsx";
import { ApprovalCard, type Approval } from "./ApprovalCard.tsx";
import { Steps } from "./Steps.tsx";
import { TalkButton } from "./TalkButton.tsx";
import { canStop, caption, heading } from "./words.ts";
import "./companion.css";

interface Props {
  reduced: boolean;
  startOpen?: boolean;
  /** Only the Playground can supply one until multi-step tasks exist. */
  approval?: Approval;
}

export function Companion({ reduced, startOpen = false, approval }: Props) {
  const { actions, shell, simulated } = useClient();
  const view = useView();
  const [wantOpen, setOpen] = useState(startOpen);
  // Neither a question nor a fix may hide inside a collapsed pill.
  const forced = approval !== undefined || view.problem !== null;
  const open = wantOpen || forced;
  const text = caption(view, shell.talkKey);
  const urgent = view.state === "problem" || view.state === "needs_approval";

  return (
    <article className="companion" data-state={view.state} data-open={open} aria-label="Companion">
      <p className="sr" role="status" aria-live={urgent ? "assertive" : "polite"}>
        {heading(view)}{urgent ? `. ${text}` : ""}
      </p>
      {open && (
        <div className="panel">
          {simulated && <p className="label simulated">Simulated</p>}
          {view.transcript && (
            <div>
              <p className="label quiet">You said</p>
              <p className="words">{view.transcript}</p>
            </div>
          )}
          {view.task && <Steps task={view.task} />}
          {view.reply && (
            <div>
              <p className="label quiet">Answer</p>
              <p className="words">{view.reply}</p>
            </div>
          )}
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
          {!view.transcript && !view.problem && !approval && (
            <p className="quiet">Nothing yet. Hold {shell.talkKey} and say “Open Finder”.</p>
          )}
          <p className="label quiet sees">
            <Eye /> Can't see your screen. Hears you only while you hold the key.
          </p>
          <div className="row">
            <button type="button" className="plain" onClick={actions.showMain}>Open window</button>
            {!forced && <TalkButton />}
          </div>
        </div>
      )}
      <div className="pill" data-tauri-drag-region="deep">
        <Line state={view.state} steps={view.task?.steps} reduced={reduced} width={84} height={40} />
        <div className="caption">
          {/* Opened, the panel already has the words. */}
          {!open && <p className="label quiet">{heading(view)}</p>}
          <p className="text" title={open ? undefined : text}>{open ? heading(view) : text}</p>
        </div>
        {canStop(view) && (
          <button type="button" className="stop" title={shell.stopKey} onClick={actions.stop}>
            Stop
          </button>
        )}
        {!forced && (
          <button
            type="button"
            className="plain chevron"
            aria-expanded={open}
            aria-label={open ? "Show less" : "Show more"}
            onClick={() => setOpen(!open)}
          >
            <svg viewBox="0 0 16 16" aria-hidden="true"><path d="M4 10l4-4 4 4" /></svg>
          </button>
        )}
      </div>
    </article>
  );
}

function Eye() {
  return (
    <svg viewBox="0 0 16 16" aria-hidden="true">
      <path d="M1.5 8S4 3.8 8 3.8 14.5 8 14.5 8 12 12.2 8 12.2 1.5 8 1.5 8ZM2.5 13.5l11-11" />
    </svg>
  );
}
