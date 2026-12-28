import threading
from dataclasses import dataclass, field

MOODS = ("neutral", "happy", "curious", "surprised", "sleepy", "sad", "love", "smug", "offended")


@dataclass
class State:
    phase: str = "idle"
    mood: str = "neutral"
    caption: str = ""
    loudness: float = 0.0
    photo: object = None
    card: tuple | None = None
    pan: float = 0.0
    tilt: float = 0.0
    lock: threading.Lock = field(default_factory=threading.Lock, repr=False)

    def set(self, **changes):
        with self.lock:
            for name, value in changes.items():
                setattr(self, name, value)

    def view(self):
        with self.lock:
            return {k: v for k, v in vars(self).items() if k != "lock"}
