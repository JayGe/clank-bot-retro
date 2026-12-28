import argparse
import queue
import subprocess
import sys
import threading
import time

import numpy as np
import pygame

from . import config, link, notify
from .bot import Bots
from .brain import Brain, provider
from .camera import Webcam
from .ears import Ears
from .face import SCREEN, Desk, Face
from .memory import Memory
from .neck import POSES, Neck
from .rivals import Lookout
from .state import State
from .voice import choose


def character():
    return (config.ROOT / "character.md").read_text()


class Clank:
    def __init__(self, settings, camera=None, ears=None, voice=None):
        self.state = State()
        self.ears = ears or Ears(settings.whisper)
        self.voice = voice or choose(settings)
        self.bots = Bots(settings.bots)
        self.brain = Brain(provider(settings), Memory(config.DATA / "memory.json"), camera or Webcam(), self.bots, character())
        self.jobs = queue.Queue()
        self.stop = threading.Event()
        self.muted = False

    def run_jobs(self):
        self.state.set(caption="Waking up. The first time takes a few minutes.")
        self.attempt(self.wake)
        while True:
            job, words = self.jobs.get()
            self.stop.clear()
            self.attempt(job, *words)
            self.state.set(phase="idle", loudness=0.0)

    def attempt(self, job, *words):
        try:
            job(*words)
        except Exception as problem:
            print(f"Clank had a problem: {problem!r}")
            plain = str(problem) if type(problem) is RuntimeError else "Something went wrong. Please try again."
            self.state.set(caption=plain, mood="sad")

    def wake(self):
        self.ears.load()
        self.voice.load()
        self.state.set(caption="", mood="happy")

    def press_talk(self):
        phase = self.state.view()["phase"]
        if phase in ("speaking", "listening"):
            self.stop.set()
        elif phase == "idle" and self.jobs.empty() and not self.muted:
            self.jobs.put((self.converse, ()))

    def toggle_mute(self):
        self.muted = not self.muted
        if self.muted and self.state.view()["phase"] == "listening":
            self.stop.set()

    def converse(self):
        self.state.set(phase="listening", caption="", photo=None, card=None, mood="neutral")
        sound = self.ears.record(self.stop, lambda level: self.state.set(loudness=level))
        if self.muted:
            return
        self.stop.clear()
        self.state.set(phase="thinking", loudness=0.0)
        said = self.ears.transcribe(sound)
        if said:
            self.reply_to(said)
        else:
            self.state.set(caption="I didn't catch that.", mood="curious")

    def reply_to(self, said):
        self.state.set(phase="thinking", caption=f"You: {said}")
        reply = self.brain.answer(said, self.show_photo)
        self.state.set(mood=reply.mood)
        self.speak(reply.text, reply.spoken)

    def spot_rival(self, rival):
        noticed = f"(Nobody spoke. You just detected a rival nearby on the home network: {rival}. React in one line.)"
        self.jobs.put((self.remark, (noticed,)))

    def remark(self, noticed):
        self.state.set(phase="thinking", caption="")
        reply = self.brain.answer(noticed, self.show_photo)
        self.state.set(mood="offended")
        self.speak(reply.text, reply.spoken)

    def show_photo(self, photo):
        self.state.set(phase="looking", photo=photo)

    def speak(self, text, spoken=None):
        self.state.set(phase="speaking", caption=text)
        self.voice.say(spoken or text, self.stop, lambda level: self.state.set(loudness=level))

    def notice(self, title, text, aloud):
        def show():
            self.state.set(card=(title, text), photo=None, caption="", mood="curious")
            if aloud:
                self.speak(f"{title}. {text}")

        self.jobs.put((show, ()))


def on_key(robot, neck, key):
    if key == pygame.K_SPACE:
        robot.press_talk()
    elif key == pygame.K_m:
        robot.toggle_mute()
    elif key == pygame.K_c:
        robot.state.set(card=None, photo=None, caption="")
    arrows = {pygame.K_LEFT: (-15, 0), pygame.K_RIGHT: (15, 0), pygame.K_UP: (0, 6), pygame.K_DOWN: (0, -6)}
    if key in arrows:
        neck.aim(neck.target[0] + arrows[key][0], neck.target[1] + arrows[key][1])


def follow_phase(neck, view, before):
    if view["phase"] != before:
        neck.aim(*POSES[view["phase"]])
    return view["phase"]


def chime(rising):
    rate = 22050
    t = np.arange(int(rate * 0.09)) / rate
    notes = (520, 780) if rising else (780, 520)
    tones = [np.sin(2 * np.pi * note * t) * np.hanning(len(t)) for note in notes]
    return pygame.mixer.Sound(buffer=(np.concatenate(tones) * 5000).astype(np.int16).tobytes())


def show(robot, whole_robot):
    pygame.mixer.init(22050, -16, 1)
    pygame.display.init()
    pygame.font.init()
    desk, face, neck = Desk(), Face(), Neck()
    flags = pygame.SCALED if whole_robot else pygame.SCALED | pygame.FULLSCREEN
    window = pygame.display.set_mode(desk.size if whole_robot else SCREEN, flags)
    pygame.display.set_caption("Clank")
    screen, clock, before = pygame.Surface(SCREEN), pygame.time.Clock(), "idle"
    sounds = {"listening": chime(True), "thinking": chime(False)}
    while True:
        for event in pygame.event.get():
            if event.type == pygame.QUIT or (event.type == pygame.KEYDOWN and event.key == pygame.K_ESCAPE):
                robot.stop.set()
                return
            if event.type == pygame.KEYDOWN:
                on_key(robot, neck, event.key)
            if event.type == pygame.MOUSEBUTTONDOWN:
                robot.press_talk()
        view = robot.state.view()
        if view["phase"] != before and view["phase"] in sounds:
            sounds[view["phase"]].play()
        before = follow_phase(neck, view, before)
        neck.step(clock.tick(30) / 1000)
        view.update(pan=neck.pan, tilt=neck.tilt, waiting=robot.bots.busy())
        face.draw(screen, view, time.monotonic(), robot.muted)
        desk.draw(window, screen, view) if whole_robot else window.blit(screen, (0, 0))
        pygame.display.flip()


def copy_link_key():
    if sys.platform != "darwin":
        return f"Clank's key is saved in {config.DATA / 'link-key.txt'}"
    subprocess.run(["pbcopy"], input=f"Bearer {link.saved_key(config.DATA / 'link-key.txt')}".encode(), check=True)
    return "Copied. Paste it as the value of a header named Authorization."


def main():
    options = argparse.ArgumentParser(description="Run Clank")
    options.add_argument("--screen", action="store_true", help="show only the face, full screen, as on the robot")
    options.add_argument("--say", help="ask one question as text, print the answer and stop")
    options.add_argument("--notify", nargs=2, metavar=("TITLE", "TEXT"), help="show a card on a running Clank")
    options.add_argument("--aloud", action="store_true", help="with --notify, also read the card aloud")
    options.add_argument("--link-key", action="store_true", help="copy the key a Grok Bot needs to answer Clank")
    chosen = options.parse_args()
    if chosen.link_key:
        print(copy_link_key())
        return
    settings = config.load()
    if chosen.notify:
        raise SystemExit(notify.send(settings.port, *chosen.notify, chosen.aloud))
    robot = Clank(settings)
    print(f"Clank is using: {settings.ai}")
    if chosen.say:
        print(robot.brain.answer(chosen.say))
        return
    print(f"Grok Bots connected: {', '.join(robot.bots.names()) or 'none yet'}")
    notify.serve(settings.port, robot.notice)
    link.serve(robot, settings.link_port, link.saved_key(config.DATA / "link-key.txt"))
    threading.Thread(target=robot.run_jobs, daemon=True).start()
    if settings.rivals:
        Lookout(robot.spot_rival).start()
    show(robot, whole_robot=not chosen.screen)
