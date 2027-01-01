import type { Turn } from "../core/store.ts";
import { Steps } from "./Steps.tsx";
import "./exchange.css";

/** What was said, what was done about it, and the answer. */
export function Exchange({ turn }: { turn: Turn }) {
  return (
    <li className="exchange">
      <p className="you words"><span className="sr">You said: </span>{turn.dictation ?? turn.transcript}</p>
      {turn.task && <Steps task={turn.task} />}
      {turn.reply && <p className="it words"><span className="sr">Answer: </span>{turn.reply}</p>}
    </li>
  );
}
