import asyncio
import struct

import pytest
from fastapi.testclient import TestClient
from starlette.websockets import WebSocketDisconnect

from bolo_gateway.providers import ProviderError, ProviderInfo, Reading
from bolo_gateway.server import create_app

TOKEN = "test-token"
AUTH = {"authorization": f"Bearer {TOKEN}"}
SECOND = bytes(32_000)


class FakeStt:
    info = ProviderInfo("fake", "stt", local=True)

    def __init__(self) -> None:
        self.error: Exception | None = None
        self.heard = b""

    async def partial(self, pcm16, lang):
        return f"{len(pcm16)} bytes"

    async def final(self, pcm16):
        if self.error:
            raise self.error
        self.heard = pcm16
        return [Reading("en", "Open Finder."), Reading("hi", "फाइंडर खोलो।")] if pcm16 else []


class FakeTts:
    info = ProviderInfo("fake", "tts", local=True)
    sample_rate = 22_050

    def __init__(self) -> None:
        self.closed = False
        self.endless = False

    async def stream(self, text, lang):
        try:
            yield text.encode()
            while self.endless:
                await asyncio.sleep(0.01)
                yield b"\0\0"
        finally:
            self.closed = True


@pytest.fixture
def parts():
    stt, tts = FakeStt(), FakeTts()
    with TestClient(create_app(stt, tts, TOKEN)) as client:
        yield client, stt, tts


def connect(client):
    return client.websocket_connect("/v1/session", headers=AUTH)


def until(ws, kind):
    """The next message of this kind, skipping partials and audio."""
    while True:
        message = ws.receive()
        if message.get("text"):
            import json

            body = json.loads(message["text"])
            if body["type"] == kind:
                return body


@pytest.mark.parametrize(
    "headers",
    [{}, {"authorization": "Bearer wrong"}, {**AUTH, "origin": "https://example.com"}],
)
def test_strangers_and_web_pages_are_refused(parts, headers):
    with (
        pytest.raises(WebSocketDisconnect),
        parts[0].websocket_connect("/v1/session", headers=headers),
    ):
        pass


def test_a_token_is_mandatory():
    with pytest.raises(ValueError):
        create_app(FakeStt(), FakeTts(), "")


def test_reports_the_real_provider_names(parts):
    with connect(parts[0]) as ws:
        ready = ws.receive_json()
    assert ready["stt"] == {"provider": "fake", "model": "stt", "local": True}


def test_an_utterance_gives_partials_then_every_reading(parts):
    client, stt, _ = parts
    with connect(client) as ws:
        ws.receive_json()
        ws.send_json({"type": "stt.start", "turn": 1})
        ws.send_bytes(SECOND)
        assert until(ws, "stt.partial")["turn"] == 1
        ws.send_json({"type": "stt.end", "turn": 1})
        final = until(ws, "stt.final")
    assert final["speech"] and [a["lang"] for a in final["alternatives"]] == ["en", "hi"]
    assert stt.heard == SECOND


def test_silence_is_reported_as_silence(parts):
    with connect(parts[0]) as ws:
        ws.receive_json()
        ws.send_json({"type": "stt.start", "turn": 1})
        ws.send_json({"type": "stt.end", "turn": 1})
        final = until(ws, "stt.final")
    assert final["speech"] is False and final["alternatives"] == []


def test_audio_outside_an_utterance_is_ignored(parts):
    client, stt, _ = parts
    with connect(client) as ws:
        ws.receive_json()
        ws.send_bytes(SECOND)
        ws.send_json({"type": "stt.start", "turn": 2})
        ws.send_bytes(b"\1\0")
        ws.send_json({"type": "stt.end", "turn": 2})
        until(ws, "stt.final")
    assert stt.heard == b"\1\0"


def test_speech_is_tagged_with_its_turn(parts):
    with connect(parts[0]) as ws:
        ws.receive_json()
        ws.send_json({"type": "tts.start", "turn": 7, "text": "hello", "lang": "en"})
        assert ws.receive_json() == {"type": "tts.begin", "turn": 7, "sample_rate": 22_050}
        frame = ws.receive_bytes()
        assert struct.unpack("<I", frame[:4])[0] == 7 and frame[4:] == b"hello"
        assert ws.receive_json() == {"type": "tts.end", "turn": 7}


def test_cancelling_speech_stops_the_provider(parts):
    client, _, tts = parts
    tts.endless = True
    with connect(client) as ws:
        ws.receive_json()
        ws.send_json({"type": "tts.start", "turn": 1, "text": "x", "lang": "en"})
        until_begin = ws.receive_json()
        assert until_begin["type"] == "tts.begin"
        ws.send_json({"type": "tts.cancel", "turn": 1})
        ws.send_json({"type": "stt.start", "turn": 2})
        ws.send_json({"type": "stt.end", "turn": 2})
        until(ws, "stt.final")
        assert tts.closed


def test_failures_are_classified_and_never_echo_content(parts):
    client, stt, _ = parts
    with connect(client) as ws:
        ws.receive_json()
        for turn, error, code in [
            (1, ProviderError("quota", "Monthly cap reached"), "quota"),
            (2, RuntimeWarning("user said: my secret"), "internal"),
        ]:
            stt.error = error
            ws.send_json({"type": "stt.start", "turn": turn})
            ws.send_json({"type": "stt.end", "turn": turn})
            failure = until(ws, "error")
            assert (failure["turn"], failure["code"]) == (turn, code)
            assert "secret" not in failure["message"]


def test_nonsense_does_not_end_the_session(parts):
    with connect(parts[0]) as ws:
        ws.receive_json()
        for bad in ["{", "[]", '{"type":"stt.start"}', '{"type":"x","turn":"y"}']:
            ws.send_text(bad)
            assert ws.receive_json()["code"] == "unsupported"
        ws.send_json({"type": "tts.start", "turn": 1, "text": "ok", "lang": "en"})
        assert ws.receive_json()["type"] == "tts.begin"
