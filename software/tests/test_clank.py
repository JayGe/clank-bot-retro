import asyncio
import json
import socket
import time
import urllib.error
import urllib.request

import numpy as np
import pytest

from clank import bot, brain, camera, config, link, notify, rivals, voice
from clank.app import Clank
from clank.brain import Brain, Demo, parse, provider
from clank.ears import Endpoint
from clank.memory import Memory
from clank.neck import Neck

PHOTO = b"\xff\xd8photo"


class Scripted:
    def __init__(self, *answers):
        self.answers, self.calls = list(answers), []

    def ask(self, system, turns, photo=None):
        self.calls.append((system, turns, photo))
        return self.answers.pop(0)


class FakeCamera:
    taken = 0

    def photo(self):
        self.taken += 1
        return PHOTO


class FakeBot:
    def __init__(self):
        self.tasks = []

    def names(self):
        return ["inbox", "finance"]

    def send(self, name, task):
        self.tasks.append((name, task))
        return ""


def make(tmp_path, *answers):
    return Brain(Scripted(*answers), Memory(tmp_path / "m.json"), FakeCamera(), FakeBot())


def test_reply_tags_are_never_spoken():
    reply = parse("[Happy] Sure! [bot: check my email] [remember: likes tea]")
    assert (reply.text, reply.mood, reply.task, reply.facts) == ("Sure!", "happy", "check my email", ["likes tea"])


def test_photo_is_taken_only_when_asked_for(tmp_path):
    clank = make(tmp_path, "[happy] Hi.", "[look]", "[surprised] A mug.")
    clank.answer("hello")
    assert clank.camera.taken == 0
    seen = []
    assert clank.answer("what is this?", seen.append).text == "A mug."
    assert (clank.camera.taken, seen, clank.ai.calls[2][2]) == (1, [PHOTO], PHOTO)


def test_a_second_look_request_does_not_loop(tmp_path):
    clank = make(tmp_path, "[look]", "[look]")
    assert "not sure" in clank.answer("what is this?").text
    assert clank.camera.taken == 1


def test_the_photo_question_says_the_photo_is_here(tmp_path):
    clank = make(tmp_path, "[look]", "[happy] A mug.")
    clank.answer("what is this?")
    asked = clank.ai.calls[1][1][-1]["content"]
    assert asked.startswith("what is this?") and "photo" in asked
    assert clank.turns[0]["content"] == "what is this?"
    assert "[look]" in clank.ai.calls[0][0] and "[look]" not in clank.ai.calls[1][0]


def test_clank_never_answers_with_silence(tmp_path):
    clank = make(tmp_path, "[happy] [remember: likes tea]", "[neutral] [bot: check email]", "[happy]")
    assert clank.answer("I like tea").text
    assert clank.answer("check my email").text
    assert clank.answer("hm").text


def test_grok_answers_without_extra_thinking_by_default():
    keys = (("grok", "k"),)
    assert provider(config.Config(ai="grok", keys=keys)).effort == "none"
    assert provider(config.Config(ai="grok", keys=keys, model="grok-4.7")).effort == "low"


def test_facts_survive_a_restart(tmp_path):
    make(tmp_path, "[happy] Noted. [remember: has a dog]").answer("I have a dog")
    later = make(tmp_path, "[happy] Hi.")
    later.answer("hi")
    assert "has a dog" in later.ai.calls[0][0]


def test_long_jobs_go_to_the_bot(tmp_path):
    clank = make(tmp_path, "[happy] I'll pass it on. [bot: inbox | summarise my inbox]")
    clank.answer("check my email")
    assert clank.bots.tasks == [("inbox", "summarise my inbox")]
    assert "inbox, finance" in clank.ai.calls[0][0]


def test_grok_request_shape(monkeypatch):
    sent = {}

    def fake(url, headers, body):
        sent.update(url=url, headers=headers, body=body)
        return {"output": [{"type": "reasoning"}, {"type": "message", "content": [{"type": "output_text", "text": "ok"}]}]}

    monkeypatch.setattr(brain, "post", fake)
    grok = provider(config.Config(ai="grok", keys=(("grok", "k"),)))
    assert grok.ask("s", [{"role": "user", "content": "what?"}], PHOTO) == "ok"
    assert sent["url"].startswith("https://api.x.ai/") and sent["body"]["store"] is False
    assert [part["type"] for part in sent["body"]["input"][0]["content"]] == ["input_image", "input_text"]


def test_no_key_means_demo(tmp_path, monkeypatch):
    for name in ("XAI_API_KEY", "OPENAI_API_KEY", "ANTHROPIC_API_KEY", "CLANK_AI"):
        monkeypatch.delenv(name, raising=False)
    path = tmp_path / ".env"
    path.write_text("CLANK_AI=grok\nXAI_API_KEY=\n")
    assert isinstance(provider(config.load(path)), Demo)
    path.write_text("CLANK_AI=grok\nXAI_API_KEY=abc\n")
    assert config.load(path).ai == "grok"


def test_listening_ends_after_speech_then_silence():
    end = Endpoint()
    blocks = [0.001] * 5 + [0.1] * 10 + [0.001] * 30
    stopped = next(i for i, level in enumerate(blocks) if end.finished(level))
    assert 23 <= stopped <= 26


def test_neck_respects_limits():
    neck = Neck()
    neck.aim(500, -500)
    for _ in range(200):
        neck.step(0.05)
    assert (neck.pan, neck.tilt) == (60, -10)


def send(port, body, kind="application/json"):
    request = urllib.request.Request(f"http://127.0.0.1:{port}/notify", body, {"Content-Type": kind})
    return urllib.request.urlopen(request).status


def test_notifications():
    cards = []
    server = notify.serve(0, lambda *card: cards.append(card))
    port = server.server_address[1]
    assert send(port, json.dumps({"title": "Tea", "text": "Ready", "speak": True}).encode()) == 204
    assert cards == [("Tea", "Ready", True)]
    for body, kind in ((b"{}", "application/json"), (b"nope", "application/json"), (b'{"title":"x"}', "text/plain")):
        with pytest.raises(urllib.error.HTTPError):
            send(port, body, kind)
    assert notify.send(port, "Post", "Here", False) == 0
    assert cards[-1] == ("Post", "Here", False)
    server.shutdown()
    server.server_close()
    assert notify.send(port, "Post", "Here", False) == "Clank isn't running."


class FakeEars:
    def load(self): ...

    def record(self, stop, on_loudness):
        return np.ones(16000, dtype="float32")

    def transcribe(self, sound):
        return "hello"


class FakeVoice:
    def __init__(self):
        self.said, self.stopped = [], False

    def load(self): ...

    def say(self, text, stop, on_loudness):
        self.said.append(text)


def robot(tmp_path):
    clank = Clank(config.Config(), FakeCamera(), FakeEars(), FakeVoice())
    clank.brain.memory = Memory(tmp_path / "m.json")
    return clank


def test_a_whole_conversation(tmp_path):
    clank = robot(tmp_path)
    clank.converse()
    assert "hello" in clank.voice.said[0]


def test_mute_blocks_listening(tmp_path):
    clank = robot(tmp_path)
    clank.toggle_mute()
    clank.press_talk()
    assert clank.jobs.empty()


def test_space_interrupts_speech(tmp_path):
    clank = robot(tmp_path)
    clank.state.set(phase="speaking")
    clank.press_talk()
    assert clank.stop.is_set() and clank.jobs.empty()


def test_a_failure_leaves_the_robot_running(tmp_path):
    clank = robot(tmp_path)
    clank.brain.ai = Scripted()
    clank.attempt(clank.converse)
    assert clank.state.view()["caption"].startswith("Something went wrong")


def test_camera_stays_off_without_permission(monkeypatch):
    opened = []
    monkeypatch.setattr(camera, "allowed", lambda: False)
    monkeypatch.setattr(camera.cv2, "VideoCapture", lambda *_: opened.append(1))
    with pytest.raises(RuntimeError, match="Privacy"):
        camera.Webcam().photo()
    assert not opened


BOTS = (("finance", ("https://example.test/f", "kf")), ("inbox", ("https://example.test/i", "ki")))


class Accepted:
    status_code = 200


def linked_robot(tmp_path, monkeypatch):
    posts = []
    monkeypatch.setattr(bot.httpx, "post", lambda url, **sent: posts.append((url, sent)) or Accepted())
    clank = robot(tmp_path)
    clank.bots.links = dict(BOTS)
    return clank, posts


def test_bots_are_read_from_settings():
    env = {"GROK_BOT_FINANCE_URL": "u", "GROK_BOT_FINANCE_KEY": "k", "GROK_BOT_WEBHOOK_URL": "", "GROK_BOT_WEBHOOK_KEY": ""}
    assert config.read_bots(env) == (("finance", ("u", "k")),)


def test_each_answer_is_matched_to_its_bot(tmp_path, monkeypatch):
    clank, posts = linked_robot(tmp_path, monkeypatch)
    assert clank.bots.send("Finance", "spending?") == clank.bots.send("inbox", "mail?") == ""
    assert [(url, sent["headers"]["Authorization"]) for url, sent in posts] == [
        ("https://example.test/f", "Bearer kf"), ("https://example.test/i", "Bearer ki")]
    jobs = [sent["json"]["job"] for _, sent in posts]
    assert clank.bots.finish(jobs[1]) == "inbox" and clank.bots.busy() == ["finance"]
    assert clank.bots.finish(jobs[1]) is None


def test_a_refused_job_is_not_waited_for(tmp_path, monkeypatch):
    clank, _ = linked_robot(tmp_path, monkeypatch)
    monkeypatch.setattr(Accepted, "status_code", 401)
    assert "didn't accept" in clank.bots.send("finance", "x") and clank.bots.busy() == []


async def call(port, key, tool, arguments):
    import httpx2 as client
    from mcp import Client
    from mcp.client.streamable_http import streamable_http_client

    async with client.AsyncClient(headers={"Authorization": f"Bearer {key}", "Host": "x.trycloudflare.com"}) as web:
        async with Client(streamable_http_client(f"http://127.0.0.1:{port}/mcp", http_client=web)) as clank:
            return (await clank.call_tool(tool, arguments)).content[0].text


def test_a_bot_can_answer_only_with_the_key(tmp_path, monkeypatch):
    clank, posts = linked_robot(tmp_path, monkeypatch)
    clank.bots.send("finance", "spending?")
    job = posts[0][1]["json"]["job"]
    with socket.socket() as free:
        free.bind(("127.0.0.1", 0))
        port = free.getsockname()[1]
    server = link.serve(clank, port, "secret")
    while not server.started:
        time.sleep(0.01)
    with pytest.raises(urllib.error.HTTPError) as refused:
        urllib.request.urlopen(urllib.request.Request(f"http://127.0.0.1:{port}/mcp", b"{}"))
    assert refused.value.code == 401
    assert "not waiting" in asyncio.run(call(port, "secret", "answer_job", {"job": "wrong", "answer": "no"}))
    assert "will say" in asyncio.run(call(port, "secret", "answer_job", {"job": job, "answer": "You spent $40."}))
    show, _ = clank.jobs.get_nowait()
    show()
    assert clank.state.view()["card"] == ("Finance", "You spent $40.") and "You spent $40." in clank.voice.said[0]
    server.should_exit = True


def test_the_link_key_is_private_and_stays_the_same(tmp_path):
    path = tmp_path / "data" / "key.txt"
    assert link.saved_key(path) == link.saved_key(path) and len(link.saved_key(path)) > 30
    assert path.stat().st_mode & 0o077 == 0


def test_switching_ai_keeps_the_conversation_and_character(tmp_path):
    path = tmp_path / "m.json"
    first = Brain(Scripted("[smug] Greetings, Jo. [remember: is called Jo]"), Memory(path), FakeCamera(), FakeBot(), "I am Clank.")
    first.answer("I'm Jo")
    second = Brain(Scripted("[happy] Jo."), Memory(path), FakeCamera(), FakeBot(), "I am Clank.")
    second.answer("who am I?")
    system, turns, _ = second.ai.calls[0]
    assert "I am Clank." in system and "is called Jo" in system
    assert [turn["content"] for turn in turns] == ["I'm Jo", "[smug] Greetings, Jo.", "who am I?"]
    assert path.stat().st_mode & 0o077 == 0


def test_a_draft_before_the_answer_is_not_spoken(monkeypatch):
    says = [{"type": "message", "content": [{"text": words}]} for words in ("Draft.", "Final.")]
    monkeypatch.setattr(brain, "post", lambda *_: {"output": says})
    ai = provider(config.Config(ai="openai", keys=(("openai", "k"),)))
    assert ai.ask("s", [{"role": "user", "content": "hi"}]) == "Final."


def test_clank_knows_which_ai_it_uses(tmp_path):
    ai = Scripted("[happy] Hi.")
    ai.model = "grok-4.3"
    Brain(ai, Memory(tmp_path / "m.json"), FakeCamera(), FakeBot()).answer("hi")
    assert "grok-4.3" in ai.calls[0][0]


def test_older_memories_still_load(tmp_path):
    path = tmp_path / "m.json"
    path.write_text('["likes tea"]')
    Memory(path).add("has a dog")
    assert Memory(path).facts() == ["likes tea", "has a dog"]


def test_rivals_are_recognised_and_resented_once():
    assert rivals.kind("_googlecast._tcp.local.", {"md": "Google Nest Mini"}) == "Google Home speaker"
    assert rivals.kind("_airplay._tcp.local.", {"model": "AudioAccessory5,1"}) == "Apple HomePod"
    assert rivals.kind("_airplay._tcp.local.", {"model": "Mac16,1"}) is None
    assert rivals.kind("_googlecast._tcp.local.", {"md": "Chromecast"}) is None
    spotted = []
    lookout = rivals.Lookout(spotted.append)
    for found in ("Apple HomePod", None, "Apple HomePod"):
        lookout.notice(found)
    assert spotted == ["Apple HomePod"]


def test_spotting_a_rival_looks_offended(tmp_path):
    clank = robot(tmp_path)
    clank.spot_rival("Apple HomePod")
    job, words = clank.jobs.get_nowait()
    job(*words)
    assert clank.state.view()["mood"] == "offended" and clank.voice.said


def test_sounds_are_spoken_but_not_shown():
    reply = parse("[offended] [sigh] A HomePod. <whisper>How sad.</whisper> [tsk] <script>x</script> [remember: owns a HomePod]")
    assert reply.spoken == "[sigh] A HomePod. <whisper>How sad.</whisper> [tsk] x"
    assert reply.text == "A HomePod. How sad. x"


class Speaker:
    def __init__(self, works=True):
        self.works, self.said = works, []

    def load(self): ...

    def pieces(self, text):
        if not self.works:
            raise voice.httpx.ConnectError("offline")
        self.said.append(text)
        yield np.ones(960, dtype="float32") * 0.1, 24000


def test_backup_voice_takes_over_when_grok_is_unreachable(monkeypatch):
    played = []
    monkeypatch.setattr(voice, "play", lambda pieces, stop, on_loudness: played.extend(pieces))
    backup = Speaker()
    voice.Voice(Speaker(works=False), backup).say("[sigh] Fine.", None, None)
    assert backup.said == ["Fine."] and len(played) == 1
    main = Speaker()
    voice.Voice(main, backup).say("[sigh] Fine.", None, None)
    assert main.said == ["[sigh] Fine."] and backup.said == ["Fine."]


def test_grok_audio_split_at_odd_bytes_is_rejoined():
    sound = np.arange(-500, 500, dtype="<i2")
    raw = sound.tobytes()
    parts = [raw[:333], raw[333:334], raw[334:]]
    assert np.array_equal(np.concatenate(list(voice.samples(parts))) * 32768, sound)


def test_voice_choice_needs_a_grok_key():
    assert voice.choose(config.Config()).main is None
    assert voice.choose(config.Config(keys=(("grok", "k"),))).main is not None
    assert voice.choose(config.Config(keys=(("grok", "k"),), voice="local")).main is None


def test_grok_voice_is_louder_but_never_clips():
    quiet, peak = voice.louder(np.array([0.1, 1.0], dtype="float32"))
    assert quiet > 0.17 and peak < 1.0
