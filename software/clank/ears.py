import queue

import numpy as np

RATE = 16000
BLOCK = 1600


class Endpoint:
    """Decides when the person has finished talking, from the loudness of each 0.1 s block."""

    def __init__(self, silence=1.0, longest=20.0, patience=6.0):
        self.silence, self.longest, self.patience = silence, longest, patience
        self.time = self.quiet = 0.0
        self.floor = None
        self.heard = False

    def finished(self, loudness):
        self.time += BLOCK / RATE
        self.floor = loudness if self.floor is None else min(self.floor * 1.02, loudness)
        if loudness > max(0.008, self.floor * 3):
            self.heard, self.quiet = True, 0.0
        else:
            self.quiet += BLOCK / RATE
        if self.time >= self.longest:
            return True
        return self.quiet >= (self.silence if self.heard else self.patience)


class Ears:
    def __init__(self, model):
        self.name = model
        self.model = None

    def load(self):
        if self.model is None:
            from faster_whisper import WhisperModel

            self.model = WhisperModel(self.name, device="cpu", compute_type="int8")

    def record(self, stop, on_loudness):
        import sounddevice

        blocks, inbox, end = [], queue.Queue(), Endpoint()
        with sounddevice.InputStream(
            samplerate=RATE, channels=1, blocksize=BLOCK, dtype="float32",
            callback=lambda data, *_: inbox.put(data[:, 0].copy()),
        ):
            while not stop.is_set():
                block = inbox.get(timeout=5)
                blocks.append(block)
                loudness = float(np.sqrt(np.mean(block**2)))
                on_loudness(min(1.0, loudness * 12))
                if end.finished(loudness):
                    break
        return np.concatenate(blocks) if end.heard else np.zeros(0, dtype="float32")

    def transcribe(self, sound):
        if len(sound) < RATE // 4:
            return ""
        self.load()
        segments, _ = self.model.transcribe(sound, language="en", vad_filter=True, beam_size=1)
        return " ".join(segment.text.strip() for segment in segments).strip()
