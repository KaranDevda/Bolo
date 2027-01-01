from datetime import date
from pathlib import Path

import bench
import pytest

from bolo_gateway.providers import ProviderError, ProviderInfo, Reading

TODAY = date(2027, 1, 10)
GOOD = "signed = 2027-01-05\ndelete_by = 2027-07-01\n"


def speaker(root: Path, name: str, consent: str | None, *clips: str) -> Path:
    folder = root / name
    folder.mkdir()
    if consent is not None:
        (folder / "consent.toml").write_text(consent)
    for clip in clips:
        with bench.wave.open(str(folder / f"{clip}.wav"), "wb") as out:
            out.setparams((1, 2, 16_000, 0, "NONE", ""))
            out.writeframes(b"\0\0" * 1600)
    return folder


def usable(root: Path, *, local: bool) -> list[str]:
    clips, _ = bench.find_clips(root, bench.load_script(), local=local, today=TODAY)
    return [f"{c.path.parent.name}/{c.prompt.id}" for c in clips]


def test_the_script_has_the_agreed_mix_and_every_part_shares_it():
    script = bench.load_script()
    parts = [script.part(n) for n in range(1, 6)]
    assert sorted(p.id for part in parts for p in part) == sorted(script.prompts)
    assert len(script.prompts) == 100
    for part in parts:
        assert [sum(p.group == g for p in part) for g in bench.GROUPS] == [6, 6, 8]


@pytest.mark.parametrize(
    "consent",
    [
        None,
        "",
        "not toml",
        "signed = 2027-01-05",
        'signed = "yes"\ndelete_by = 2027-07-01',
        "signed = 2027-01-05\ndelete_by = 2027-01-10",
        "signed = 2027-01-11\ndelete_by = 2027-07-01",
    ],
)
def test_clips_without_valid_consent_are_never_used(tmp_path, consent):
    speaker(tmp_path, "s01", consent, "e01")
    assert usable(tmp_path, local=True) == []


def test_cloud_providers_hear_only_speakers_who_agreed_to_it(tmp_path):
    speaker(tmp_path, "s01", GOOD, "e01")
    speaker(tmp_path, "s02", GOOD + "cloud = true\n", "e01")
    speaker(tmp_path, "s03", GOOD + 'cloud = "ask me"\n', "e01")
    assert usable(tmp_path, local=False) == ["s02/e01"]
    assert usable(tmp_path, local=True) == ["s01/e01", "s02/e01", "s03/e01"]


def test_opening_the_wrong_app_is_never_counted_as_a_plain_miss():
    assert bench.judge("open:Finder", "open:Finder") == "right"
    assert bench.judge("open:Finder", "ask:Notes|Finder") == "asked"
    assert bench.judge("open:Finder", "ask:Notes") == "missed"
    assert bench.judge("open:Finder", "other") == "missed"
    assert bench.judge("open:Finder", "open:Notes") == "wrong app"
    for quiet in ("do_not", "stop", "no", "unknown_app"):
        assert bench.judge(quiet, "open:Finder") == "wrong app"


def test_the_likely_range_is_wide_for_few_clips():
    low, high = bench.likely_range(34, 40)
    assert (round(low, 2), round(high, 2)) == (0.71, 0.93)
    assert bench.likely_range(5, 5)[0] < 0.6


class Fake:
    info = ProviderInfo("Fake", "one", local=True)

    def __init__(self) -> None:
        self.calls = 0

    async def partial(self, pcm16, lang):
        return ""

    async def final(self, pcm16):
        self.calls += 1
        if self.calls == 3:
            raise ProviderError("timeout", "private words")
        return [Reading("en", "private words")]


async def scored(root: Path) -> str:
    script, stt = bench.load_script(), Fake()
    clips, _ = bench.find_clips(root, script, local=True, today=TODAY)
    results = await bench.listen(stt, clips)
    return bench.report(stt, script, results, ["open:Finder", "other"])


def test_a_report_counts_failures_as_misses_and_holds_no_words(tmp_path):
    speaker(tmp_path, "s01", GOOD, "e01", "x01")
    text = bench.asyncio.run(scored(tmp_path))
    assert "| English | 1 | 100% |" in text
    assert "| Hinglish | 1 | 0% |" in text
    assert "Failed: 1 timeout." in text
    assert "98 of 100 lines have no clip" in text
    assert "private" not in text
    assert "SYNTHETIC" not in text


def test_a_report_on_synthetic_speech_says_so_first(tmp_path):
    speaker(tmp_path, "s01", GOOD + "synthetic = true\n", "e01", "x01")
    assert bench.asyncio.run(scored(tmp_path)).startswith("**SYNTHETIC SPEECH")


def test_a_name_cannot_be_used_as_a_speaker_code():
    for name in ("asha", "s1", "../s01"):
        with pytest.raises(SystemExit):
            bench.record(name, 1)
