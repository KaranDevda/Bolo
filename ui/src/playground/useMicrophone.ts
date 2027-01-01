import { useEffect, useState } from "react";
import { rms } from "./rms.ts";

/** The browser's own microphone, for looking at the line with a real voice. Nothing is kept. */
export function useMicrophone(on: boolean, onLevel: (level: number) => void, onFail: () => void) {
  const [live, setLive] = useState(false);
  useEffect(() => {
    if (!on) return;
    let stopped = false;
    let end = () => {};
    navigator.mediaDevices.getUserMedia({ audio: true }).then(
      (stream) => {
        const audio = new AudioContext();
        const ear = audio.createAnalyser();
        audio.createMediaStreamSource(stream).connect(ear);
        const samples = new Float32Array(ear.fftSize);
        const timer = setInterval(() => {
          ear.getFloatTimeDomainData(samples);
          onLevel(rms(samples));
        }, 33);
        end = () => {
          clearInterval(timer);
          stream.getTracks().forEach((t) => t.stop());
          void audio.close();
        };
        if (stopped) end();
        else setLive(true);
      },
      () => !stopped && onFail(),
    );
    return () => {
      stopped = true;
      setLive(false);
      end();
    };
  }, [on, onLevel, onFail]);
  return live;
}
