"""The contract every speech provider implements, local or cloud."""

from __future__ import annotations

from collections.abc import AsyncIterator
from dataclasses import dataclass
from typing import Literal, Protocol

Lang = Literal["en", "hi"]
ErrorCode = Literal["auth", "quota", "timeout", "network", "unsupported", "internal"]

SAMPLE_RATE = 16_000


class ProviderError(Exception):
    def __init__(self, code: ErrorCode, message: str) -> None:
        super().__init__(message)
        self.code: ErrorCode = code


@dataclass(frozen=True)
class ProviderInfo:
    """Shown to the user as is, so it must be true."""

    provider: str
    model: str
    local: bool


@dataclass(frozen=True)
class Reading:
    """One way of hearing an utterance."""

    lang: Lang
    text: str


class SpeechToText(Protocol):
    info: ProviderInfo

    async def partial(self, pcm16: bytes, lang: Lang) -> str: ...
    async def final(self, pcm16: bytes) -> list[Reading]:
        """Best readings of the whole utterance. Empty when nobody spoke."""
        ...

    async def dictate(self, pcm16: bytes, lang: Lang) -> str:
        """Free text rather than a command, whole or so far. Empty when nobody spoke."""
        ...


class TextToSpeech(Protocol):
    info: ProviderInfo
    sample_rate: int

    def stream(self, text: str, lang: Lang) -> AsyncIterator[bytes]:
        """PCM16 mono chunks. Closing the iterator cancels synthesis."""
        ...
