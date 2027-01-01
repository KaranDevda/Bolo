import { useEffect, useState } from "react";
import { useClient } from "../core/react.tsx";
import { Icon } from "../design/Icon.tsx";

/** Says "Copied" only once the clipboard has taken the text. */
export function CopyButton({ text, onCopied }: { text: string; onCopied?(): void }) {
  const { actions } = useClient();
  const [result, setResult] = useState<"copied" | "failed" | null>(null);
  useEffect(() => setResult(null), [text]);
  const copy = () =>
    actions.copyText(text).then(
      () => {
        setResult("copied");
        onCopied?.();
      },
      () => setResult("failed"),
    );
  return (
    <button type="button" className="primary" disabled={!text.trim()} onClick={copy}>
      <Icon name={result === "copied" ? "check" : "copy"} />
      <span aria-live="polite">
        {result === "copied" ? "Copied" : result === "failed" ? "Couldn't copy. Try again" : "Copy"}
      </span>
    </button>
  );
}
