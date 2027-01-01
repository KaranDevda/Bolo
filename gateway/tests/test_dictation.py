from fastapi.testclient import TestClient

from bolo_gateway.providers import ProviderInfo, Reading
from bolo_gateway.server import create_app


class Ears:
    info = ProviderInfo("Fake", "ears", local=True)

    async def partial(self, pcm16, lang):
        return "a command"

    async def final(self, pcm16):
        return [Reading("en", "a command"), Reading("hi", "एक आदेश")]

    async def dictate(self, pcm16, lang):
        return f"free text in {lang}"


class Mouth:
    info = ProviderInfo("Fake", "mouth", local=True)
    sample_rate = 16_000


def heard(**extra):
    client = TestClient(create_app(Ears(), Mouth(), "t"))
    with client.websocket_connect("/v1/session", headers={"authorization": "Bearer t"}) as ws:
        ws.receive_json()
        for start in ({"mode": "dictation", "lang": "hi"}, extra):
            ws.send_json({"type": "stt.start", "turn": 1, **start})
            ws.send_bytes(b"\1\0" * 1600)
            ws.send_json({"type": "stt.end", "turn": 1})
            final = ws.receive_json()
            yield [(r["lang"], r["text"]) for r in final["alternatives"]]


def test_dictation_gives_one_reading_and_does_not_leak_into_the_next_turn():
    dictated, commanded = heard()
    assert dictated == [("hi", "free text in hi")]
    assert [lang for lang, _ in commanded] == ["en", "hi"]


def test_an_unknown_dictation_language_is_english():
    _, second = heard(mode="dictation", lang="xx")
    assert second == [("en", "free text in en")]
