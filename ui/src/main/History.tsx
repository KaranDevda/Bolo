import { useState } from "react";
import { CopyButton } from "../companion/CopyButton.tsx";
import { Steps } from "../companion/Steps.tsx";
import { useClient, useView } from "../core/react.tsx";
import { busy, type Turn } from "../core/store.ts";
import { Icon } from "../design/Icon.tsx";

/** What came of a turn, judged only by what was recorded. */
export function outcome({ task, reply, dictation }: Turn): [text: string, tone?: "good" | "bad" | "text"] {
  if (dictation) return ["Dictated", "text"];
  if (task?.steps.some((s) => s.status === "failed")) return ["Didn't work", "bad"];
  if (task?.steps.some((s) => s.status === "cancelled")) return ["Stopped"];
  if (task?.steps.every((s) => s.status === "done")) return ["Done", "good"];
  return reply ? ["Answered"] : ["No answer"];
}

const time = new Intl.DateTimeFormat(undefined, { hour: "numeric", minute: "2-digit" });

export function History() {
  const { actions } = useClient();
  const { history, state } = useView();
  const [find, setFind] = useState("");
  const wanted = find.trim().toLowerCase();
  const shown = history
    .filter((t) => [t.transcript, t.reply, t.dictation].some((s) => s?.toLowerCase().includes(wanted)))
    .reverse();
  return (
    <>
      <header>
        <h1>History</h1>
        <p className="quiet">The last 30 turns since you opened the app. It's kept in memory only and is gone when you quit.</p>
      </header>
      {history.length > 0 && (
        <label className="find">
          <Icon name="search" />
          <input type="search" aria-label="Search history" placeholder="Search" value={find} onChange={(e) => setFind(e.target.value)} />
        </label>
      )}
      {shown.length > 0 ? (
        <ol className="log">
          {shown.map((t) => {
            const [text, tone] = outcome(t);
            return (
              <li key={t.turn} className="sheet">
                <div className="heading">
                  <span className="tag" data-tone={tone}>{text}</span>
                  <time className="label quiet" dateTime={new Date(t.at).toISOString()}>{time.format(t.at)}</time>
                </div>
                <p className="words said">{t.dictation ?? t.transcript}</p>
                {t.task && <Steps task={t.task} />}
                {t.reply && <p className="words quiet">{t.reply}</p>}
                <div className="row">
                  {t.dictation ? (
                    <CopyButton text={t.dictation} />
                  ) : (
                    <button type="button" disabled={busy(state)} onClick={() => actions.ask(t.transcript ?? "")}>Ask again</button>
                  )}
                </div>
              </li>
            );
          })}
        </ol>
      ) : (
        <p className="quiet">{history.length ? `Nothing matches “${find}”.` : "Nothing yet. What you say and what came of it will show here."}</p>
      )}
    </>
  );
}
