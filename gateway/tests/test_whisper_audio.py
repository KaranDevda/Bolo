import numpy as np

from bolo_gateway.whisper_local import audio_ctx, has_speech, to_samples


def tone(seconds: float, level: float) -> np.ndarray:
    t = np.arange(int(16_000 * seconds)) / 16_000
    return (level * np.sin(2 * np.pi * 220 * t)).astype(np.float32)


def test_silence_and_hiss_are_not_speech():
    assert not has_speech(np.zeros(16_000, np.float32))
    assert not has_speech(tone(1, 0.002))
    assert not has_speech(np.zeros(0, np.float32))


def test_a_short_word_in_a_long_silence_is_speech():
    assert has_speech(np.concatenate([np.zeros(32_000, np.float32), tone(0.2, 0.05)]))


def test_audio_window_stays_in_the_safe_range():
    assert audio_ctx(tone(1, 0.1)) == 768
    assert audio_ctx(tone(20, 0.1)) == 1064
    assert audio_ctx(tone(60, 0.1)) == 1500


def test_an_odd_trailing_byte_is_dropped():
    assert len(to_samples(b"\0\0\1")) == 1
