import type { StepStatus } from "../core/generated/StepStatus";
import type { Task } from "../core/generated/Task";
import "./steps.css";

const said: Record<StepStatus, string> = {
  waiting: "Not started",
  active: "In progress",
  done: "Done",
  failed: "Didn't work",
  cancelled: "Cancelled",
};

export function Steps({ task }: { task: Task }) {
  return (
    <ol className="steps" aria-label={task.title}>
      {task.steps.map((s) => (
        <li key={s.label} data-status={s.status}>
          <span>{s.label}</span>
          <span className="label">{s.evidence ?? said[s.status]}</span>
        </li>
      ))}
    </ol>
  );
}
