import { useLayoutEffect, useRef } from "react";
import { mount, useAppearance, useClient, useView } from "../core/react.tsx";
import "../design/base.css";
import { Companion } from "./Companion.tsx";

/** Room for the shadow. */
const MARGIN = 12;

function CompanionWindow() {
  const { actions } = useClient();
  const { reduced } = useAppearance(useView().settings);
  const frame = useRef<HTMLDivElement>(null);
  // The window is exactly as big as what it shows, so it never blocks clicks beside it.
  useLayoutEffect(() => {
    const fit = new ResizeObserver(([entry]) => {
      const box = entry?.borderBoxSize[0];
      if (box) actions.resizeCompanion(Math.ceil(box.inlineSize), Math.ceil(box.blockSize));
    });
    fit.observe(frame.current!);
    return () => fit.disconnect();
  }, [actions]);
  return (
    <div ref={frame} style={{ position: "absolute", bottom: 0, width: "max-content", padding: MARGIN }}>
      <Companion reduced={reduced} />
    </div>
  );
}

void mount(<CompanionWindow />);
