"""whisper.cpp on this machine. A development baseline, not the product's Hindi quality."""

from __future__ import annotations

import asyncio
import math
import os
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path
from typing import Any

import numpy as np
import numpy.typing as npt

from .providers import SAMPLE_RATE, Lang, ProviderError, ProviderInfo, Reading

Samples = npt.NDArray[np.float32]

# Whisper encodes 50 frames a second. Fewer frames are faster, but below about 768 the decoder
# starts repeating itself.
MIN_AUDIO_CTX = 768
MAX_AUDIO_CTX = 1500
# Without a cap a confused decoder can loop for seconds.
MAX_TOKENS = 48
MAX_DICTATION_TOKENS = 200
# Loudest 100 ms below this counts as silence. Whisper invents words when given silence.
SILENCE_RMS = 0.004

PROMPTS: dict[Lang, str] = {
    "en": "Open Finder. Open Chrome. Open Notes. Finder kholo. Stop.",
    "hi": "फाइंडर खोलो। क्रोम खोलो। नोट्स खोल दो। सफारी ओपन करो। रुको। बस।",
}


def to_samples(pcm16: bytes) -> Samples:
    usable = len(pcm16) - len(pcm16) % 2
    return np.frombuffer(pcm16[:usable], dtype="<i2").astype(np.float32) / 32768.0


def has_speech(samples: Samples) -> bool:
    window = SAMPLE_RATE // 10
    if len(samples) < window:
        return False
    frames = samples[: len(samples) // window * window].reshape(-1, window)
    return bool(np.sqrt((frames**2).mean(axis=1)).max() >= SILENCE_RMS)


def audio_ctx(samples: Samples) -> int:
    needed = math.ceil(len(samples) / SAMPLE_RATE * 50) + 64
    return min(MAX_AUDIO_CTX, max(MIN_AUDIO_CTX, needed))


class WhisperLocal:
    def __init__(self, model_path: Path) -> None:
        if not model_path.is_file():
            raise ProviderError("unsupported", f"Speech model not found at {model_path}")
        # Imported here so protocol tests do not need the native library.
        from pywhispercpp.model import Model

        self.info = ProviderInfo("whisper.cpp", model_path.stem.removeprefix("ggml-"), local=True)
        self._model: Any = Model(
            str(model_path),
            n_threads=4,
            print_progress=False,
            print_realtime=False,
            redirect_whispercpp_logs_to=os.devnull,
        )
        # One decode at a time: the model is not safe to share between threads.
        self._worker = ThreadPoolExecutor(1, thread_name_prefix="whisper")

    def _decode(self, samples: Samples, lang: Lang, free: bool = False) -> str:
        shortest = int(SAMPLE_RATE * 1.1)
        if len(samples) < shortest:
            samples = np.pad(samples, (0, shortest - len(samples)))
        segments = self._model.transcribe(
            samples,
            language=lang,
            # Sample commands help with commands, and would pull free text towards them.
            initial_prompt="" if free else PROMPTS[lang],
            audio_ctx=audio_ctx(samples),
            single_segment=not free,
            no_context=True,
            max_tokens=MAX_DICTATION_TOKENS if free else MAX_TOKENS,
            temperature_inc=0.0,
        )
        return " ".join(s.text for s in segments).strip()

    async def _run(self, samples: Samples, lang: Lang, free: bool = False) -> str:
        loop = asyncio.get_running_loop()
        return await loop.run_in_executor(self._worker, self._decode, samples, lang, free)

    async def partial(self, pcm16: bytes, lang: Lang) -> str:
        samples = to_samples(pcm16)
        return await self._run(samples, lang) if has_speech(samples) else ""

    async def dictate(self, pcm16: bytes, lang: Lang) -> str:
        samples = to_samples(pcm16)
        return await self._run(samples, lang, free=True) if has_speech(samples) else ""

    async def final(self, pcm16: bytes) -> list[Reading]:
        samples = to_samples(pcm16)
        if not has_speech(samples):
            return []
        readings = [Reading(lang, await self._run(samples, lang)) for lang in ("en", "hi")]
        return [r for r in readings if r.text]
