import { useEffect, useState } from "react";

export interface Approval {
  /** The exact action, as `Action::describe` words it. */
  action: string;
  /** Payments, permanent deletion and the like. A spoken yes is refused. */
  clickOnly: boolean;
  /** Milliseconds, comparable with Date.now(). */
  expiresAt: number;
}

interface Props {
  approval: Approval;
  onApprove(): void;
  onDecline(): void;
}

export function ApprovalCard({ approval, onApprove, onDecline }: Props) {
  const [now, setNow] = useState(Date.now);
  useEffect(() => {
    const timer = setInterval(() => setNow(Date.now()), 500);
    return () => clearInterval(timer);
  }, []);
  const left = Math.max(0, Math.ceil((approval.expiresAt - now) / 1000));
  return (
    <section className="approval" role="alertdialog" aria-labelledby="ask" aria-describedby="exact">
      <p id="ask">{approval.clickOnly ? "This needs a click from you" : "Is this right?"}</p>
      <p id="exact" className="words">{approval.action}</p>
      <p className="label quiet" aria-live="off">
        {left > 0 ? `Good for ${left} s, this once` : "Expired. Ask again to get a new one."}
      </p>
      <div className="row">
        <button type="button" onClick={onDecline}>Don't do it</button>
        <button type="button" className="primary" disabled={left === 0} onClick={onApprove}>
          Do it once
        </button>
      </div>
    </section>
  );
}
