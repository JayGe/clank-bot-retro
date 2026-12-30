# Clank

**The AI desk robot you build yourself.** He talks, he sees, he remembers you, and he puts your Grok Bots to work.

![Clank wakes up on a desk, comes apart into his 3D-printed parts and electronics, turns around with each part named, and goes back together](hardware/pictures/clank.gif)

<details>
<summary><b>See what he can do</b></summary>

![Clank talks, greets Sam by name, says good morning with the weather, turns the lamp off, shows a message from a Grok Bot, says a print has turned to spaghetti, hushes, helps with homework as Milo, and switches to Claude](hardware/pictures/what-he-does.gif)

</details>

This is the real design with his real screens, animated. [Download it as a
video](https://github.com/jon-lange/clank-bot/raw/main/hardware/pictures/clank.mp4).

[Website](https://heyclank.dev) · [Build him](hardware/README.md) · [Meet him on your Mac](#meet-him-on-your-mac) · [Talk to him](docs/using.md) ·
[Connect a Grok Bot](docs/grok-bots.md) · [Get help](docs/help.md)

Say "Hey Clank" and he wakes up, turns to you and answers. Ask what's on your desk and he takes a look. Say "put me
through to my chief of staff" and you are talking to your own Grok Bot, through a robot with opinions.

Mention another assistant and he takes it personally.

## What he does

- **Talks.** Say his name, then just carry on. Say it again to interrupt him.
- **Introduces himself.** The first time he sees you, he says hello, asks your name and your town, offers to learn your
  face, asks how funny he should be, and shows you how to use him. Say "show me around" to do it again.
- **Knows your face, and keeps your secrets.** Say "remember my face, I'm Sam" and he greets you by name. From then on,
  [strangers](docs/privacy.md) learn nothing about you. He keeps numbers that describe your face, never a picture.
- **Runs your Grok Bots.** "Have my chief of staff find a dentist." He passes it on and tells you when the answer comes.
  Each person at home can have [their own](docs/grok-bots.md#a-bot-for-one-person).
- **Switches the lights.** "Turn the desk lamp off." He runs the lamps, plugs and scenes you [put on his list](docs/smart-home.md).
- **Uses your gadgets.** "What's the thermostat at?" He can use [any device or service with an MCP server](docs/gadgets.md)
  that you put on his list.
- **Learns new skills.** Say "I'm stuck" and he asks the right questions until you see it. A skill is [one text file](docs/skills.md)
  that anyone can write and share. It changes what he says, never what he does.
- **Chats with other Clanks.** "Talk to Pip about coffee." [Two of them](docs/gadgets.md#another-clank) hold the conversation aloud.
- **Starts your day.** A good morning by name, with the weather. Between talks he shows the time.
- **Uses the AI you like.** Grok, ChatGPT, Claude or one on your own computer. Say "switch to Claude" and he keeps his
  voice, his memories and his attitude.
- **Keeps an eye out.** "Watch my print." He says when it is done, or when it turns to spaghetti. "Where did I leave my phone?" He remembers.
- **Reads your hands.** Wave and he listens. Hold up a palm and he hushes. Thumbs up means yes.
- **Has a life of his own.** He looks around, nods off when left alone, plays Pong with his own eyes, and has a
  comment when you come back.
- **Remembers.** What you tell him stays, whichever AI he uses.
- **Shows what matters.** Messages from your Bots, your iPhone and your own programs appear on his face.
- **Has a personality.** It's one text file. Turn his humor up to 100, or write someone new. Milo, for one, is a
  tutor who never just gives the answer.

![Sixteen faces: Clank offended, asking, talking, waiting, thinking and smug, Juno with a message, Pip surprised and in love, and Clank listening, busy with a Bot, asleep with his microphone off, doubtful, winking, laughing and relieved](hardware/pictures/faces.png)

## What you need

| | |
|---|---|
| **Parts** | About $340 for the electronics: a Raspberry Pi 5, a square touchscreen, a camera, two motors and the sound board. [Full list](hardware/README.md#main-parts) |
| **Tools** | A 3D printer, a soldering iron and a multimeter |
| **Size** | 124 mm wide and 185 mm tall |
| **AI** | A key for Grok, ChatGPT or Claude. Their makers charge you for what you use |

### Specs

| | Minimum: he talks and shows his face | Recommended: everything |
|---|---|---|
| **Computer** | Raspberry Pi 5, 2 GB | Raspberry Pi 5, 4 GB |
| **Cooling and power** | Active Cooler, 27 W supply | Same |
| **Memory card** | 32 GB | 64 GB |
| **Screen** | HyperPixel 4.0 Square Touch | Same |
| **Microphone and speaker** | Any USB ones | reSpeaker Lite and a small speaker |
| **Camera** | None, but he can't see you | Camera Module 3 Wide |
| **Movement** | None | Two servos, a motor board and a 6 V supply |
| **Body** | None | 3D printed, about 350 g of PETG |
| **Internet** | Needed for the AI and his voice | Same |
| **Electronics cost** | About $225, plus a microphone and speaker | About $340 |

The memory card sizes and the numbers below are from his previous speech model.

Measured on a 4 GB Pi 5 with the camera, microphone and screen on, before the motors were connected:

| | Processor | Memory, whole system |
|---|---|---|
| **Waiting** | About 21% | 0.7 to 0.8 GB |
| **Turning speech into text**, about 0.4 seconds a sentence | Up to 90% | Up to 0.95 GB |

The 2 GB minimum is an estimate from these numbers. Nobody has tried 1 or 2 GB yet, and 1 GB would be tight. A Pi 4
doesn't fit the head.

## Build your own

1. Press **Use this template** on GitHub to get your own copy.
2. [Meet him on your Mac](#meet-him-on-your-mac), before you buy anything.
3. [Buy the parts and print the body](hardware/README.md), then follow the [build guide](hardware/build-guide/README.md): 22 steps, each with a clip.
   Step 2 [puts the software on the robot](docs/setup.md).
4. [Give him a personality](docs/personality.md), and [teach him a skill](docs/skills.md).

Building with a coding agent? Give it this:

> Read README.md, hardware/README.md and docs/setup.md. Then help me build Clank one step at a time. Stop at every
> measurement and wait for my answer. Never ask me to paste a key in the chat.

## Meet him on your Mac

You need [Rust](https://rustup.rs).

```bash
git clone https://github.com/jon-lange/clank-bot && cd clank-bot
cp .env.example .env
cargo run --release
```

Put your key in `.env`. Without one he runs as a demo. [An old phone can be his face](docs/using.md#a-phone-as-his-face). Press the space bar to talk, or say "Hey Clank".

## How it fits together

```mermaid
flowchart LR
    You([You]) <-->|voice, face, touch| Clank
    subgraph Clank [Clank, on a Raspberry Pi 5]
        Software[His name, your speech,<br/>memories and timers]
        Motors[Motor board]
        Software --> Motors
    end
    Clank <-->|words, and a photo when you ask| AI[Grok, ChatGPT, Claude<br/>or your own AI]
    Clank <-->|jobs and answers| Bots[Your Grok Bots]
    Clank <-->|only what you list| Gadgets[Your gadgets<br/>and other Clanks]
    Phone[Your iPhone] -->|notifications, over Bluetooth| Clank
```

It's all one Rust program, plus a small one that keeps the motors within safe limits. He hears his name and turns your
speech into text on his own computer, so sound from your room never goes to an AI. Faces, hands and things are recognized
there too. [What goes where](docs/privacy.md).

## Join in

Built one? [Show us](https://github.com/jon-lange/clank-bot/issues), with a picture. New characters, skills, bodies and fixes are
welcome: [start here](CONTRIBUTING.md).

## Thanks

[GPTARS](https://github.com/poboisvert/GPTARS_Interstellar), and the
[TARS replica by Charles Diaz](https://www.hackster.io/charlesdiaz/how-to-build-your-own-replica-of-tars-from-interstellar-224833)
it grew from, are why this robot exists. Clank's design and software are his own.

The idea to let him use gadgets and chat with other Clanks came from Andrew Coon ([@BotsDreamToo](https://x.com/BotsDreamToo)).

## Support Clank

Clank is free and open source. The best ways to help are to star the repo, build your own, share photos of it, and
report anything that doesn't fit or work.

## Community-launched token
A community token was launched on pump.fun and creator fees were routed to this GitHub.
I did not create or launch it. I’ve claimed some fees and am using them for Clank development.
This is not an official token, I’m not promoting it, and this note is temporary while things settle.
The project is the open-source robot.
Contract (for reference only): 6jQc5gPrhEQwQFztyvhNMTdJABNmdzYVWu95cKaVpump

## License

[Apache 2.0](LICENSE). The name listener is from k2-fsa, the face finder is YuNet, the print watcher is from
[ha-print-failure-monitor](https://github.com/somus/ha-print-failure-monitor) and the font is Bricolage Grotesque;
their licenses are beside them in `crates/clank/assets`. Emoji come from Noto Emoji.
[TinyASR](https://github.com/dkaraush/tinyasr), Apache 2.0, turns speech into text. A trimmed copy is in `vendor/tinyasr`.
He downloads its model, and [Silero VAD](https://github.com/snakers4/silero-vad), MIT, which tells a voice from other sounds.
He also downloads SFace, two MediaPipe hand models and YOLOX from [OpenCV](https://huggingface.co/opencv), all Apache 2.0.
