"""One WebSocket, one client, one turn at a time. Protocol: docs/VOICE_ARCHITECTURE.md."""

from __future__ import annotations

import asyncio
import contextlib
import hmac
import json
import logging
import struct
import time
from collections.abc import Coroutine
from dataclasses import asdict
from typing import Any

from fastapi import FastAPI, WebSocket, WebSocketDisconnect

from .providers import SAMPLE_RATE, Lang, ProviderError, Reading, SpeechToText, TextToSpeech

log = logging.getLogger("bolo.gateway")

PARTIAL_INTERVAL = 0.45
MIN_NEW_AUDIO = int(SAMPLE_RATE * 0.3) * 2
MAX_UTTERANCE = SAMPLE_RATE * 2 * 30


class Session:
    def __init__(self, ws: WebSocket, stt: SpeechToText, tts: TextToSpeech) -> None:
        self.ws, self.stt, self.tts = ws, stt, tts
        self.audio = bytearray()
        self.stt_turn: int | None = None
        self.lang: Lang = "en"
        # The language being dictated, or None while listening for a command.
        self.dictating: Lang | None = None
        self.listening: asyncio.Task[None] | None = None
        self.speaking: asyncio.Task[None] | None = None

    async def run(self) -> None:
        await self.ws.send_json(
            {"type": "ready", "stt": asdict(self.stt.info), "tts": asdict(self.tts.info)}
        )
        try:
            while True:
                message = await self.ws.receive()
                if message["type"] == "websocket.disconnect":
                    return
                if (data := message.get("bytes")) is not None:
                    self.on_audio(data)
                elif (text := message.get("text")) is not None:
                    await self.on_command(text)
        finally:
            await self.cancel(self.listening)
            await self.cancel(self.speaking)

    def on_audio(self, data: bytes) -> None:
        if self.stt_turn is not None and len(self.audio) < MAX_UTTERANCE:
            self.audio.extend(data)

    async def on_command(self, text: str) -> None:
        try:
            command = json.loads(text)
            kind, turn = command["type"], int(command["turn"])
        except (ValueError, KeyError, TypeError):
            await self.ws.send_json(
                {"type": "error", "turn": 0, "code": "unsupported", "message": "Malformed command"}
            )
            return
        match kind:
            case "stt.start":
                await self.cancel(self.listening)
                self.audio.clear()
                self.stt_turn = turn
                self.dictating = None
                if command.get("mode") == "dictation":
                    self.dictating = "hi" if command.get("lang") == "hi" else "en"
                self.listening = self.spawn(turn, self.partials(turn))
            case "stt.end" if turn == self.stt_turn:
                # Let a partial already in the decoder finish; its result is dropped.
                await self.cancel(self.listening)
                self.stt_turn = None
                self.listening = self.spawn(
                    turn, self.final(turn, bytes(self.audio), self.dictating)
                )
                self.audio.clear()
            case "stt.cancel":
                await self.cancel(self.listening)
                self.stt_turn = None
                self.audio.clear()
            case "tts.start":
                await self.cancel(self.speaking)
                lang: Lang = "hi" if command.get("lang") == "hi" else "en"
                self.speaking = self.spawn(turn, self.speak(turn, str(command["text"]), lang))
            case "tts.cancel":
                await self.cancel(self.speaking)

    def spawn(self, turn: int, work: Coroutine[Any, Any, None]) -> asyncio.Task[None]:
        async def guarded() -> None:
            try:
                await work
            except ProviderError as e:
                await self.fail(turn, e.code, str(e))
            except (WebSocketDisconnect, RuntimeError):
                log.info("client went away")
            except Exception as e:
                # The type only: messages can contain what the user said.
                log.error("turn failed: %s", type(e).__name__)
                await self.fail(turn, "internal", "Speech processing failed")

        return asyncio.create_task(guarded())

    async def fail(self, turn: int, code: str, message: str) -> None:
        with contextlib.suppress(WebSocketDisconnect, RuntimeError):
            await self.ws.send_json(
                {"type": "error", "turn": turn, "code": code, "message": message}
            )

    @staticmethod
    async def cancel(task: asyncio.Task[None] | None) -> None:
        if task and not task.done():
            task.cancel()
            with contextlib.suppress(asyncio.CancelledError):
                await task

    async def partials(self, turn: int) -> None:
        heard, last = 0, ""
        while True:
            await asyncio.sleep(PARTIAL_INTERVAL)
            if len(self.audio) - heard < MIN_NEW_AUDIO:
                continue
            heard = len(self.audio)
            audio = bytes(self.audio)
            if self.dictating:
                text = await self.stt.dictate(audio, self.dictating)
            else:
                text = await self.stt.partial(audio, self.lang)
            if text and text != last:
                last = text
                await self.ws.send_json({"type": "stt.partial", "turn": turn, "text": text})

    async def final(self, turn: int, audio: bytes, dictating: Lang | None) -> None:
        began = time.perf_counter()
        if dictating:
            text = await self.stt.dictate(audio, dictating)
            readings = [Reading(dictating, text)] if text else []
        else:
            readings = await self.stt.final(audio)
        await self.ws.send_json(
            {
                "type": "stt.final",
                "turn": turn,
                "speech": bool(readings),
                "alternatives": [asdict(r) for r in readings],
                "decode_ms": round((time.perf_counter() - began) * 1000),
            }
        )

    async def speak(self, turn: int, text: str, lang: Lang) -> None:
        # The core has already worked out the user's language, so later partials can use it.
        self.lang = lang
        prefix = struct.pack("<I", turn)
        await self.ws.send_json(
            {"type": "tts.begin", "turn": turn, "sample_rate": self.tts.sample_rate}
        )
        async for chunk in self.tts.stream(text, lang):
            await self.ws.send_bytes(prefix + chunk)
        await self.ws.send_json({"type": "tts.end", "turn": turn})


def create_app(stt: SpeechToText, tts: TextToSpeech, token: str) -> FastAPI:
    if not token:
        raise ValueError("a token is required")
    app = FastAPI(docs_url=None, redoc_url=None, openapi_url=None)
    busy = asyncio.Lock()

    @app.websocket("/v1/session")
    async def session(ws: WebSocket) -> None:
        offered = ws.headers.get("authorization", "")
        # Browsers always send Origin; the core never does. This keeps web pages out.
        if "origin" in ws.headers or not hmac.compare_digest(
            offered.encode(), f"Bearer {token}".encode()
        ):
            await ws.close(code=4401)
            return
        if busy.locked():
            await ws.close(code=4409)
            return
        async with busy:
            await ws.accept()
            with contextlib.suppress(WebSocketDisconnect):
                await Session(ws, stt, tts).run()

    return app
