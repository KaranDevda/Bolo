import { type KeyboardEvent, type PointerEvent, useEffect, useRef } from "react";
import { useClient, useView } from "../core/react.tsx";
import { Icon } from "../design/Icon.tsx";
import { canTalk } from "./words.ts";

/** Hold with the pointer, or with Space or Return. */
export function TalkButton({ label = "Hold to talk" }: { label?: string }) {
  const { actions } = useClient();
  const view = useView();
  const held = useRef(false);

  const down = () => {
    if (held.current || !canTalk(view)) return;
    held.current = true;
    actions.talk();
  };
  const up = () => {
    if (!held.current) return;
    held.current = false;
    actions.release();
  };
  // Losing the window while holding must not leave the microphone open.
  useEffect(() => {
    window.addEventListener("blur", up);
    return () => {
      window.removeEventListener("blur", up);
      up();
    };
  }, []);

  const isKey = (e: KeyboardEvent) => e.key === " " || e.key === "Enter";
  return (
    <button
      type="button"
      className="primary"
      disabled={!canTalk(view)}
      title={canTalk(view) ? undefined : "Speech isn't ready yet"}
      onPointerDown={(e: PointerEvent<HTMLButtonElement>) => {
        if (e.button !== 0) return;
        e.currentTarget.setPointerCapture(e.pointerId);
        down();
      }}
      onPointerUp={up}
      onPointerCancel={up}
      onKeyDown={(e) => {
        if (!isKey(e)) return;
        e.preventDefault();
        down();
      }}
      onKeyUp={(e) => isKey(e) && up()}
      onBlur={up}
    >
      <Icon name="mic" />{view.state === "listening" ? "Let go when done" : label}
    </button>
  );
}
