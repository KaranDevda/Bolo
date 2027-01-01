import { type ReactNode, useId, useState } from "react";
import { Icon, type IconName } from "../design/Icon.tsx";
import "./cards.css";

/** Result cards. Each shows exactly what it will act on, and acts only through the handlers it is
    given. Until the agent can produce these results, only the Playground renders them. */
interface FrameProps {
  icon: IconName;
  kind: string;
  title: string;
  children: ReactNode;
  actions: ReactNode;
}

function Frame({ icon, kind, title, children, actions }: FrameProps) {
  const id = useId();
  return (
    <section className="card arrive" aria-labelledby={id}>
      <header><span className="badge"><Icon name={icon} /></span><div><p className="label quiet">{kind}</p><h3 id={id}>{title}</h3></div></header>
      {children}
      <div className="row">{actions}</div>
    </section>
  );
}

export interface Message { app: string; to: string; subject?: string; body: string }

/** Email and chat. Editing ends before sending starts, so what is approved is what is shown. */
export function MessageCard({ message, onSend, onDiscard }: { message: Message; onSend(m: Message): void; onDiscard(): void }) {
  const [draft, setDraft] = useState(message);
  const [editing, setEditing] = useState(false);
  return (
    <Frame
      icon={draft.subject === undefined ? "chat" : "mail"}
      kind={draft.app}
      title={`To ${draft.to}`}
      actions={
        <>
          <button type="button" className="plain" onClick={onDiscard}>Discard</button>
          <button type="button" onClick={() => setEditing(!editing)}>
            <Icon name={editing ? "check" : "pencil"} />{editing ? "Done" : "Edit"}
          </button>
          <button type="button" className="primary" disabled={editing || !draft.body.trim()} onClick={() => onSend(draft)}>
            Approve and send
          </button>
        </>
      }
    >
      {draft.subject !== undefined &&
        (editing ? (
          <input type="text" aria-label="Subject" value={draft.subject} onChange={(e) => setDraft({ ...draft, subject: e.target.value })} />
        ) : (
          <p className="subject">{draft.subject}</p>
        ))}
      {editing ? (
        <textarea aria-label="Message" rows={4} value={draft.body} onChange={(e) => setDraft({ ...draft, body: e.target.value })} />
      ) : (
        <p className="words body">{draft.body}</p>
      )}
    </Frame>
  );
}

export interface Event { title: string; date: string; start: string; minutes: number; people: string[] }

export function EventCard({ event, onSave }: { event: Event; onSave(e: Event): void }) {
  const [draft, setDraft] = useState(event);
  const [editing, setEditing] = useState(false);
  const day = new Date(`${draft.date}T${draft.start}`);
  return (
    <Frame
      icon="calendar"
      kind="Calendar"
      title={draft.title}
      actions={
        <>
          <button type="button" onClick={() => setEditing(!editing)}>
            <Icon name={editing ? "check" : "pencil"} />{editing ? "Done" : "Edit"}
          </button>
          <button type="button" className="primary" disabled={editing} onClick={() => onSave(draft)}>Save event</button>
        </>
      }
    >
      {editing ? (
        <div className="row">
          <input type="date" aria-label="Date" value={draft.date} onChange={(e) => e.target.value && setDraft({ ...draft, date: e.target.value })} />
          <input type="time" aria-label="Start" value={draft.start} onChange={(e) => e.target.value && setDraft({ ...draft, start: e.target.value })} />
        </div>
      ) : (
        <div className="when">
          <p className="day"><span>{day.toLocaleDateString("en", { month: "short" })}</span>{day.getDate()}</p>
          <div>
            <p>{day.toLocaleDateString("en", { weekday: "long" })}, {day.toLocaleTimeString("en", { hour: "numeric", minute: "2-digit" })}</p>
            <p className="quiet">{draft.minutes} minutes with {draft.people.join(", ")}</p>
          </div>
        </div>
      )}
    </Frame>
  );
}

export interface FileResult { name: string; type: string; folder: string }

export function FileCard({ file, onOpen, onReveal }: { file: FileResult; onOpen(): void; onReveal(): void }) {
  return (
    <Frame
      icon="file"
      kind={file.type}
      title={file.name}
      actions={
        <>
          <button type="button" onClick={onReveal}>Show in folder</button>
          <button type="button" className="primary" onClick={onOpen}>Open</button>
        </>
      }
    >
      <p className="quiet words">{file.folder}</p>
    </Frame>
  );
}

export interface Research { query: string; summary: string; sources: { title: string; site: string }[] }

export function ResearchCard({ research, onOpen }: { research: Research; onOpen(site: string): void }) {
  return (
    <Frame icon="globe" kind="Web research" title={research.query} actions={<p className="label quiet">{research.sources.length} sources</p>}>
      <p className="words">{research.summary}</p>
      <ul className="sources">
        {research.sources.map((s) => (
          <li key={s.site}>
            <button type="button" className="plain" onClick={() => onOpen(s.site)}>
              <span>{s.title}</span><span className="label quiet">{s.site}</span>
            </button>
          </li>
        ))}
      </ul>
    </Frame>
  );
}

export interface CodeChange { project: string; file: string; diff: string[]; passed: number; failed: number }

export function CodeCard({ change, onApply }: { change: CodeChange; onApply(): void }) {
  const [open, setOpen] = useState(true);
  const ok = change.failed === 0;
  return (
    <Frame
      icon="code"
      kind={change.project}
      title={change.file}
      actions={
        <>
          <span className="tag" data-tone={ok ? "good" : "bad"}>{ok ? `${change.passed} tests pass` : `${change.failed} tests fail`}</span>
          <button type="button" aria-expanded={open} onClick={() => setOpen(!open)}>{open ? "Hide changes" : "Review changes"}</button>
          <button type="button" className="primary" disabled={!ok || !open} onClick={onApply}>Apply changes</button>
        </>
      }
    >
      {open && (
        <pre className="diff" tabIndex={0} aria-label="Changes">
          {change.diff.map((l, i) => <code key={i} data-sign={l[0]}>{l}{"\n"}</code>)}
        </pre>
      )}
    </Frame>
  );
}
