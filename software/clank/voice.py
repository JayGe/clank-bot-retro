import subprocess
import sys

import httpx
import numpy as np

from .config import DATA
from .speech import plain

GROK_RATE = 24000


def samples(parts):
    left = b""
    for part in parts:
        data = left + part
        whole = len(data) - len(data) % 2
        left = data[whole:]
        if whole:
            yield np.frombuffer(data[:whole], "<i2").astype("float32") / 32768


def louder(sound):
    return np.tanh(sound * 1.9)


class Grok:
    def __init__(self, key, name):
        self.key, self.name = key, name

    def pieces(self, text):
        body = {
            "text": text,
            "voice_id": self.name,
            "language": "en",
            "text_normalization": True,
            "optimize_streaming_latency": 1,
            "output_format": {"codec": "pcm", "sample_rate": GROK_RATE},
        }
        headers = {"Authorization": f"Bearer {self.key}"}
        with httpx.stream("POST", "https://api.x.ai/v1/tts", headers=headers, json=body, timeout=15) as answer:
            answer.raise_for_status()
            for sound in samples(answer.iter_bytes()):
                yield louder(sound), GROK_RATE


class Piper:
    def __init__(self, name, folder):
        self.name, self.folder = name, folder
        self.model = None

    def load(self):
        if self.model is None:
            from piper import PiperVoice

            path = self.folder / f"{self.name}.onnx"
            if not path.exists():
                self.folder.mkdir(parents=True, exist_ok=True)
                command = [sys.executable, "-m", "piper.download_voices", "--data-dir", str(self.folder), self.name]
                subprocess.run(command, check=True)
            self.model = PiperVoice.load(path)

    def pieces(self, text):
        self.load()
        for chunk in self.model.synthesize(text):
            yield chunk.audio_float_array.astype("float32"), chunk.sample_rate


def play(pieces, stop, on_loudness):
    import sounddevice

    speaker = None
    try:
        for sound, rate in pieces:
            if speaker is None:
                speaker = sounddevice.OutputStream(samplerate=rate, channels=1, dtype="float32", latency=0.15)
                speaker.start()
            for start in range(0, len(sound), rate // 25):
                if stop.is_set():
                    speaker.abort()
                    return
                block = sound[start : start + rate // 25]
                on_loudness(min(1.0, float(np.sqrt(np.mean(block**2))) * 6))
                speaker.write(block.reshape(-1, 1))
        if speaker:
            speaker.stop()
    finally:
        on_loudness(0.0)
        if speaker:
            speaker.close()


class Voice:
    def __init__(self, main, backup):
        self.main, self.backup = main, backup

    def load(self):
        self.backup.load()

    def say(self, text, stop, on_loudness):
        if self.main:
            try:
                pieces = self.main.pieces(text)
                first = next(pieces)
            except (httpx.HTTPError, StopIteration) as problem:
                print(f"Grok's voice isn't available, using the backup: {type(problem).__name__}")
            else:
                return play(started(first, pieces), stop, on_loudness)
        play(self.backup.pieces(plain(text)), stop, on_loudness)


def started(first, rest):
    yield first
    yield from rest


def choose(settings):
    key = settings.key("grok")
    main = Grok(key, settings.voice) if key and settings.voice != "local" else None
    return Voice(main, Piper("en_US-amy-medium", DATA / "voices"))
