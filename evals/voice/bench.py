"""Scores speech-to-text providers on the same consented clips. How to use it: README.md here.

Prints counts and timings. What people said is never saved, and is shown only with --show.
"""

from __future__ import annotations

import argparse
import asyncio
import contextlib
import hashlib
import json
import math
import os
import platform
import re
import statistics
import subprocess
import sys
import tempfile
import time
import tomllib
import wave
from collections import Counter
from collections.abc import Callable, Sequence
from concurrent.futures import ThreadPoolExecutor
from dataclasses import asdict, dataclass
from datetime import date
from pathlib import Path
from typing import Literal

from bolo_gateway.macos_say import SAY, VOICES
from bolo_gateway.providers import SAMPLE_RATE, ProviderError, Reading, SpeechToText
from bolo_gateway.whisper_local import WhisperLocal

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[1]
CLIPS = HERE / "clips"
GROUPS = ("english", "hindi", "hinglish")
PARTS = 5


def whisper() -> SpeechToText:
    default = ROOT / "models" / "ggml-small-q5_1.bin"
    return WhisperLocal(Path(os.environ.get("BOLO_STT_MODEL", default)))


# A provider joins the benchmark by implementing SpeechToText and being named here.
PROVIDERS: dict[str, Callable[[], SpeechToText]] = {"whisper": whisper}

Outcome = Literal["right", "asked", "missed", "wrong app"]


class Refused(Exception):
    """A clip, or a speaker, that must not be used."""


@dataclass(frozen=True)
class Prompt:
    id: str
    group: str
    text: str
    expected: str


@dataclass(frozen=True)
class Script:
    apps: dict[str, str]
    prompts: dict[str, Prompt]

    def part(self, number: int) -> list[Prompt]:
        """Every fifth line of each language, so each speaker reads the same mix."""
        return [
            p
            for group in GROUPS
            for i, p in enumerate(p for p in self.prompts.values() if p.group == group)
            if i % PARTS == number - 1
        ]


@dataclass(frozen=True)
class Consent:
    delete_by: date
    cloud: bool
    synthetic: bool


@dataclass(frozen=True)
class Clip:
    path: Path
    prompt: Prompt
    synthetic: bool


@dataclass(frozen=True)
class Result:
    clip: Clip
    readings: list[Reading]
    ms: float
    error: str | None


def load_script(path: Path = HERE / "prompts.toml") -> Script:
    data = tomllib.loads(path.read_text())
    prompts = {
        id: Prompt(id, group, text, expected)
        for group in GROUPS
        for id, (text, expected) in data[group].items()
    }
    return Script(data["apps"], prompts)


def read_consent(folder: Path, today: date) -> Consent:
    """Anything missing or unclear counts as no consent."""
    try:
        data = tomllib.loads((folder / "consent.toml").read_text())
    except FileNotFoundError:
        raise Refused("no consent.toml") from None
    except tomllib.TOMLDecodeError:
        raise Refused("consent.toml cannot be read") from None
    signed, delete_by = data.get("signed"), data.get("delete_by")
    if type(signed) is not date or type(delete_by) is not date:
        raise Refused("consent.toml needs signed and delete_by dates")
    if signed > today:
        raise Refused("consent is dated in the future")
    if today >= delete_by:
        raise Refused(f"these clips were to be deleted by {delete_by}. Delete them")
    return Consent(delete_by, data.get("cloud") is True, data.get("synthetic") is True)


def find_clips(
    root: Path, script: Script, *, local: bool, today: date
) -> tuple[list[Clip], list[str]]:
    """The clips this provider may hear, and why any others were left out."""
    clips: list[Clip] = []
    left_out: list[str] = []
    for folder in sorted(p for p in root.iterdir() if p.is_dir()) if root.is_dir() else []:
        try:
            consent = read_consent(folder, today)
            if not local and not consent.cloud:
                raise Refused("did not agree to cloud services")
        except Refused as e:
            left_out.append(f"{folder.name}: {e}")
            continue
        for path in sorted(folder.glob("*.wav")):
            if prompt := script.prompts.get(path.stem):
                clips.append(Clip(path, prompt, consent.synthetic))
            else:
                left_out.append(f"{folder.name}/{path.name}: not in the script")
    return clips, left_out


def read_wav(path: Path) -> bytes:
    with wave.open(str(path)) as audio:
        if (audio.getframerate(), audio.getnchannels(), audio.getsampwidth()) != (
            SAMPLE_RATE,
            1,
            2,
        ):
            raise SystemExit(f"{path.name} is not 16 kHz mono 16-bit. Record it again.")
        return bytes(audio.readframes(audio.getnframes()))


async def listen(stt: SpeechToText, clips: Sequence[Clip]) -> list[Result]:
    """One clip at a time, so that clips do not slow each other down."""
    # The first decode also loads the model, which a running app has already done.
    with contextlib.suppress(ProviderError):
        await stt.final(read_wav(clips[0].path))
    results = []
    for clip in clips:
        pcm = read_wav(clip.path)
        readings: list[Reading] = []
        error = None
        began = time.perf_counter()
        try:
            readings = await stt.final(pcm)
        except ProviderError as e:
            error = e.code
        results.append(Result(clip, readings, (time.perf_counter() - began) * 1000, error))
    return results


def cargo(*args: str, stdin: str | None = None) -> str:
    """Runs one of the core's examples. With no stdin it keeps the terminal, for recording."""
    path = f"{Path.home()}/.cargo/bin:{os.environ['PATH']}"
    done = subprocess.run(  # noqa: S603
        ["cargo", "run", "-q", "-p", "bolo-core", "--example", *args],  # noqa: S607
        cwd=ROOT,
        env={**os.environ, "PATH": path},
        input=stdin,
        stdout=None if stdin is None else subprocess.PIPE,
        text=True,
    )
    if done.returncode:
        raise SystemExit(done.returncode)
    return done.stdout or ""


def understand(script: Script, results: Sequence[Result]) -> list[str]:
    """What the real command grammar makes of each clip."""
    clips = [[asdict(r) for r in result.readings] for result in results]
    answer = cargo("interpret", stdin=json.dumps({"apps": script.apps, "clips": clips}))
    labels: list[str] = json.loads(answer)
    return labels


def judge(expected: str, got: str) -> Outcome:
    if got == expected:
        return "right"
    if got.startswith("open:"):
        return "wrong app"
    app = expected.removeprefix("open:")
    if got.startswith("ask:") and app != expected and app in got.removeprefix("ask:").split("|"):
        return "asked"
    return "missed"


def likely_range(right: int, total: int) -> tuple[float, float]:
    """95% Wilson interval: how far off a score from this few clips could be."""
    z, p = 1.96, right / total
    middle = p + z * z / (2 * total)
    spread = z * math.sqrt(p * (1 - p) / total + z * z / (4 * total * total))
    scale = 1 + z * z / total
    return (middle - spread) / scale, (middle + spread) / scale


def percentile(values: Sequence[float], q: float) -> float:
    ordered = sorted(values)
    return ordered[max(1, math.ceil(len(ordered) * q)) - 1]


def fingerprint(clips: Sequence[Clip]) -> str:
    """The same for two runs only if they used exactly the same audio and script."""
    digest = hashlib.sha256((HERE / "prompts.toml").read_bytes())
    for clip in clips:
        digest.update(clip.path.read_bytes())
    return digest.hexdigest()[:12]


def report(
    stt: SpeechToText, script: Script, results: Sequence[Result], labels: Sequence[str]
) -> str:
    clips = [r.clip for r in results]
    judged = [
        (r, judge(r.clip.prompt.expected, got)) for r, got in zip(results, labels, strict=True)
    ]
    speakers = len({c.path.parent for c in clips})
    people = "1 speaker" if speakers == 1 else f"{speakers} speakers"
    where = "on this Mac" if stt.info.local else "cloud"
    lines = [
        f"{date.today()}, {stt.info.provider} `{stt.info.model}`, {where}. "
        f"{platform.machine()}, macOS {platform.mac_ver()[0]}. "
        f"{len(clips)} clips, {people}, clip set `{fingerprint(clips)}`.",
        "",
        "| Speech | Clips | Understood | Likely range | Asked first | Missed | Opened wrong app |",
        "|---|---|---|---|---|---|---|",
    ]
    if any(c.synthetic for c in clips):
        lines[0:0] = ["**SYNTHETIC SPEECH. Proves the runner works, says nothing of quality.**", ""]
    for group in GROUPS:
        count = Counter(outcome for r, outcome in judged if r.clip.prompt.group == group)
        if total := count.total():
            low, high = likely_range(count["right"], total)
            lines.append(
                f"| {group.title()} | {total} | {count['right'] / total:.0%} "
                f"| {low:.0%} to {high:.0%} | {count['asked']} | {count['missed']} "
                f"| {count['wrong app']} |"
            )
    times = [r.ms for r in results if r.error is None]
    if times:
        lines += [
            "",
            f"Whole clip to final text: median {statistics.median(times):.0f} ms, "
            f"p95 {percentile(times, 0.95):.0f} ms.",
        ]
    if errors := Counter(r.error for r in results if r.error):
        lines += ["", "Failed: " + ", ".join(f"{n} {code}" for code, n in errors.items()) + "."]
    if absent := len(script.prompts) - len({c.prompt.id for c in clips}):
        lines += ["", f"Incomplete: {absent} of {len(script.prompts)} lines have no clip."]
    return "\n".join(lines)


def run(names: Sequence[str], root: Path, show: bool) -> None:
    script = load_script()
    for name in names:
        stt = PROVIDERS[name]()
        clips, left_out = find_clips(root, script, local=stt.info.local, today=date.today())
        for reason in left_out:
            print(f"Left out {reason}.", file=sys.stderr)
        if not clips:
            raise SystemExit(f"No clips in {root} that {name} may use. See evals/voice/README.md.")
        results = asyncio.run(listen(stt, clips))
        labels = understand(script, results)
        print(f"\n{report(stt, script, results, labels)}")
        if show:
            for r, got in zip(results, labels, strict=True):
                if (outcome := judge(r.clip.prompt.expected, got)) != "right":
                    heard = " / ".join(x.text for x in r.readings) or r.error or "nothing"
                    print(
                        f"{r.clip.path.parent.name}/{r.clip.prompt.id} {outcome}: "
                        f"{r.clip.prompt.text!r} heard as {heard!r}, taken as {got}",
                        file=sys.stderr,
                    )


def record(speaker: str, part: int) -> None:
    if not re.fullmatch(r"s\d{2}", speaker):
        raise SystemExit("Use a code such as s01, never a name.")
    folder = CLIPS / speaker
    try:
        read_consent(folder, date.today())
    except Refused as e:
        raise SystemExit(f"{speaker}: {e}. See evals/voice/README.md.") from None
    lines = [p for p in load_script().part(part) if not (folder / f"{p.id}.wav").exists()]
    if not lines:
        raise SystemExit(f"{speaker} has already recorded part {part}.")
    cargo("record_clips", str(folder), *(f"{p.id}={p.text}" for p in lines))


def synthetic(names: Sequence[str], show: bool) -> None:
    """The whole runner on the Mac's own voices, in a folder that is deleted afterwards."""
    with tempfile.TemporaryDirectory(prefix="voice-bench-") as root:
        folder = Path(root) / "synthetic"
        folder.mkdir()
        (folder / "consent.toml").write_text(
            "signed = 2027-01-01\ndelete_by = 9999-01-01\nsynthetic = true\n"
        )

        def say(prompt: Prompt) -> None:
            voice = VOICES["hi" if prompt.group == "hindi" else "en"]
            out = folder / f"{prompt.id}.wav"
            subprocess.run(  # noqa: S603
                [SAY, "-v", voice, "-o", out, f"--data-format=LEI16@{SAMPLE_RATE}", "-f", "-"],
                input=prompt.text.encode(),
                check=True,
            )

        with ThreadPoolExecutor(4) as pool:
            list(pool.map(say, load_script().prompts.values()))
        run(names, Path(root), show)


def main() -> None:
    parser = argparse.ArgumentParser(prog="scripts/voice-bench.sh", description=__doc__)
    commands = parser.add_subparsers(dest="command", required=True)
    recording = commands.add_parser("record", help="record one speaker's lines")
    recording.add_argument("speaker", help="a code such as s01")
    recording.add_argument("part", type=int, choices=range(1, PARTS + 1))
    for name, about in (
        ("run", "score providers on the recorded clips"),
        ("synthetic", "try the runner on the Mac's own voices"),
    ):
        scoring = commands.add_parser(name, help=about)
        scoring.add_argument("provider", nargs="*", default=["whisper"])
        scoring.add_argument("--show", action="store_true", help="show misses with their words")
    args = parser.parse_args()
    if args.command == "record":
        record(args.speaker, args.part)
        return
    if unknown := set(args.provider) - set(PROVIDERS):
        parser.error(f"unknown provider {', '.join(unknown)}. Known: {', '.join(PROVIDERS)}")
    if args.command == "run":
        run(args.provider, CLIPS, args.show)
    else:
        synthetic(args.provider, args.show)


if __name__ == "__main__":
    main()
