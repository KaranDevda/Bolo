"""The macOS system voice. Development only: commercial terms have not been checked."""

from __future__ import annotations

import asyncio
import tempfile
import wave
from collections.abc import AsyncIterator
from pathlib import Path

from .providers import Lang, ProviderError, ProviderInfo

SAY = "/usr/bin/say"
VOICES: dict[Lang, str] = {"en": "Rishi", "hi": "Lekha"}
CHUNK_FRAMES = 1024


class MacosSay:
    sample_rate = 22_050

    def __init__(self) -> None:
        self.info = ProviderInfo("macOS system voice", " and ".join(VOICES.values()), local=True)

    async def stream(self, text: str, lang: Lang) -> AsyncIterator[bytes]:
        with tempfile.TemporaryDirectory(prefix="speech-") as folder:
            out = Path(folder) / "line.wav"
            # Text goes through stdin so it can never be read as an option.
            process = await asyncio.create_subprocess_exec(
                SAY,
                *("-v", VOICES[lang], "-o", str(out)),
                f"--data-format=LEI16@{self.sample_rate}",
                *("-f", "-"),
                stdin=asyncio.subprocess.PIPE,
                stdout=asyncio.subprocess.DEVNULL,
                stderr=asyncio.subprocess.DEVNULL,
            )
            try:
                await process.communicate(text.encode())
            finally:
                if process.returncode is None:
                    process.kill()
                    await process.wait()
            if process.returncode != 0 or not out.exists():
                raise ProviderError("internal", "The system voice could not speak this line")
            with wave.open(str(out)) as audio:
                while chunk := audio.readframes(CHUNK_FRAMES):
                    yield chunk
