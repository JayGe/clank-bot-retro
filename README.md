# Clank

Build your own AI desk robot. This repo has everything you need: the shopping list, the 3D prints, the wiring and the
software. Fork it, give yours a name and a personality, and make it yours.

![Clank, a small black desk robot, looks around on a desk and gets a message](hardware/pictures/clank.gif)

Say "Hey Clank" and he wakes up, looks at you and answers. He sees, he remembers you, and he holds a grudge against every smart speaker in your house. He
also has staff: tell him "have my Bot check my email", or say "put me through to my chief of staff" and talk to your own
Grok Bot through him.

**We are building the first one in public, so nobody has finished one yet.** The software runs on a Mac today, so you can
meet him before you buy anything.

| Works today | Still to prove |
|---|---|
| Talking, hearing his name, seeing and remembering, on a Mac | Anything on the real robot |
| Setup and start on a pretend Raspberry Pi, with the real Pi packages | The real screen, camera and sound board |
| Grok Bots, against a pretend Bot over real connections | A long run with a real Bot |
| Grok, ChatGPT and Claude, with real accounts | Notifications from a real iPhone |
| The motor program, in an emulated chip | The real motors and their strength |
| The design, in a computer model | How the real parts fit |

## Make your own

1. Press **Use this template** on GitHub, or fork it.
2. [Meet him on your Mac](#try-him-on-a-mac).
3. [Give him your own personality](#give-him-a-personality).
4. [Buy the parts and print the body](hardware/README.md).
5. [Put the software on the robot](#put-it-on-the-robot).

## Try him on a Mac

You need [Rust](https://rustup.rs) and CMake.

```bash
git clone https://github.com/jon-lange/clank-bot && cd clank-bot
cp .env.example .env
cargo run --release
```

Add your own key to `.env`: Grok, OpenAI or Claude. One is enough, and he can use them all. Without a key he runs as a
demo.

| Key | What it does |
|---|---|
| Space, or click | Talk. Press again to finish early, or to interrupt |
| M | Microphone off or on |
| Arrows | Move the head |
| C | Clear the card or photo |
| Esc | Quit |

Or leave the keys alone and talk to him:

- **"Hey Clank, what's on my desk?"** Then just carry on. He listens a few seconds more after each answer.
- **"Hey Clank, stop."** His name interrupts him while he talks.
- **"Set your humor to 60."** So do honesty and volume, from 0 to 100. A nod to TARS.
- **"Remind me at three to call the dentist."** Timers ring without internet, and survive a restart.
- **"Switch to Claude."** Or to Grok or ChatGPT. He stays himself, with the same voice and memories.
- **"Ask ChatGPT if tea is better than coffee."** He passes on its answer.
- **"Put me through to Claude."** Now you talk to that AI itself, until you say "goodbye".
- **"Good night."** He sleeps, shows the time and keeps your messages until you talk to him.

Got your own AI server, such as Ollama or LM Studio? Fill in the `CLANK_OWN` lines in `.env`.

## Show a notification

```bash
target/release/clank notify "Laundry" "The machine is done."
```

Add `loud` at the end and he reads it aloud. Any program on the same computer can do this, also by posting to
`http://127.0.0.1:8765/notify`:

```bash
curl http://127.0.0.1:8765/notify --json '{"title": "Laundry", "text": "Done.", "aloud": true}'
```

Your Grok Bots can show cards too.

**From your iPhone**, once he runs on the robot. Pair them over Bluetooth, with no app and no cloud:

```bash
target/release/clank phone
```

He then shows each new notification, silently. Think about who can see your desk: that includes messages and codes. Stop it
with **Forget This Device** on the iPhone. Nobody has tried this with a real iPhone yet, and Android isn't supported.

## Give him a personality

![Nine faces: Clank offended, asking, talking, waiting, thinking and smug, Juno with a message, Pip surprised and in love](hardware/pictures/faces.png)

A personality is one file in `characters/`. Copy `clank.md`, change it and pick it in `.env`:

```
name: Pip
voice: eve
color: #6cc24a
humor: 60
honesty: 90

You are Pip, a small black desk robot...
```

```
CLANK_CHARACTER=pip
```

The name he answers to, the voice, the color and his humor and honesty follow the file. A name of two syllables or more
is heard best. Everything after the empty line is who he is, in plain
words. His memories stay when you switch the character or the AI. Clank, Juno and Pip are there to start from.

## Connect a Grok Bot

Start Clank. In a second window, run this with your Bot's name:

```bash
cargo run --release -- connect chief of staff
```

It walks you through three steps and ends with a real test message to the Bot. Then just talk:

- **"Have my chief of staff find a dentist."** Clank passes it on and tells you when the answer comes.
- **"Put me through to my chief of staff."** Now every word goes to that Bot, and Clank speaks its answers. Say
  "goodbye" to get Clank back.

A Bot starts a new run for each message, so an answer takes as long as the Bot needs. It can ask you a question, and
the answer still arrives if Clank was restarted in between.

Bots answer through a public address that leads only to Clank's Bot tools, behind a key. With
[Tailscale](https://tailscale.com) signed in, that address stays the same. Otherwise `cloudflared` opens a new one each
time, and `clank link` shows it again. Bots can never use the camera or the motors, and can't switch the microphone on:
he listens after an answer only if you had just asked that Bot something.

All your Bots share that key. A Bot sees only the jobs you give it, but any of them can put a card on the screen.

## Put it on the robot

Do this before you print or wire anything: a Pi, a screen and a USB microphone on the table are enough to see if it works.

1. Install **Raspberry Pi OS Lite (64-bit)** with Raspberry Pi Imager. In its settings, add your Wi-Fi and switch on SSH.
2. Put the program on the motor board: hold **BOOT**, tap **RESET**, let go, and copy `firmware/clank-motors.uf2` onto
   the drive called RPI-RP2.
3. Copy this folder to the Pi, with your `.env`, and set it up:

```bash
rsync -a --exclude target --exclude node_modules --exclude data --exclude .git --exclude .env ./ clank@clank.local:clank/
```

```bash
scp .env clank@clank.local:clank/
```

```bash
ssh -t clank@clank.local 'cd clank && deploy/setup.sh && sudo reboot'
```

To update him later, repeat all but the `scp`: the Pi keeps its own settings.

Clank starts by himself. To test every part, stop him first with `sudo systemctl stop clank`, then run
`target/release/clank check` and `target/release/clank motors try`. `journalctl -u clank -n 50` shows what went wrong.

| On the robot | What it does |
|---|---|
| Press the button | Talk. Press again to finish early, or to interrupt |
| Hold the button | Microphone off or on |
| Touch the screen | Put a card away. Otherwise the same as the button |

**Turn him off** by saying "turn yourself off", then "yes". Unplug him when the screen is dark: cutting the power while he
runs can damage the memory card.

## If something is wrong

Run `target/release/clank check` first. It tests every part and says what to do.

| What you see | Try this |
|---|---|
| "Hey Clank" does nothing | Is the microphone off? Press **M**, or hold the button. On a Mac, allow the microphone for your terminal |
| He hears the wrong words | Come closer, or turn down the music. Press to talk instead of calling him |
| He talks with a computer voice | He can't reach the online voice. Check your key, its credit and the internet |
| He uses another AI than you chose | Yours gave an error, so he took the next one. The window or `journalctl` says why |
| A Bot never answers | Run `clank link`. Without Tailscale the address changes at each start, so give the Bot the new one |
| The head doesn't move | Check the 6 V adapter, the fuse and the motor board's USB cable |
| The head moves the wrong way | Set `CLANK_PAN_BACKWARDS=on` or `CLANK_TILT_BACKWARDS=on` in `.env` |
| He restarts, or the Pi reports low power | Use the 27 W power supply. The motors need their own 6 V adapter |
| The screen stays black | Its maker says it is [not fully compatible with recent Raspberry Pi OS versions](https://shop.pimoroni.com/products/hyperpixel-4-square) yet. Your old settings are in `/boot/firmware/config.txt.before-clank` |

## Privacy

- To hear his name he listens to the room all the time. That happens on your own computer, and he forgets it again after
  about a second. **M** or holding the button switches the microphone off, and `CLANK_WAKE=off` stops it for good.
- Your speech becomes text on your own computer. The text, recent conversation, memories and any photo go to the AI you
  chose. His replies go to xAI to be spoken, or to OpenAI if you
  have no Grok key. `CLANK_VOICE=local` keeps his voice on your own computer.
- He takes a photo only when a question needs one, and shows it to you.
- On the robot, the camera also looks for your face while you talk, so he can turn to you. The screen says **Camera on**,
  and those pictures are never kept or sent. `CLANK_FOLLOW=off` stops it.
- He looks for smart speakers on your network, to be jealous of. The AI is told only the type. `CLANK_RIVALS=off` stops it.
- iPhone notifications come straight from the phone, only after you pair it. They are shown, never saved or sent to an AI.
- Memories, timers and Bot jobs are in `data/`. Delete them while he is closed.

## Find your way

| Folder | What is in it |
|---|---|
| `characters` | Personalities, one file each |
| `crates/clank` | The robot's software, one folder per feature |
| `crates/clank-motion` | How the head moves and where it must stop, shared with the motor board |
| `firmware` | The motor board's program, and an emulated chip to test it on |
| `hardware` | Parts, wiring, 3D model and print files |
| `deploy` | Setup for the Raspberry Pi |

Coding agents and people follow the same short rules, in [AGENTS.md](AGENTS.md). Want to help? [Start here](CONTRIBUTING.md).

| Test | What it proves |
|---|---|
| `scripts/check.sh` | Every part by itself, and a whole talk with a pretend Bot. Run it before each commit |
| `scripts/firmware-try.sh` | The motor board's program, in an emulated chip |
| `scripts/rehearse.sh` | The finished robot on a pretend Raspberry Pi: setup, start, screen, Bot, motors and button. Needs Docker or OrbStack |

## Thanks

[GPTARS](https://github.com/poboisvert/GPTARS_Interstellar), and the
[TARS replica by Charles Diaz](https://www.hackster.io/charlesdiaz/how-to-build-your-own-replica-of-tars-from-interstellar-224833)
it grew from, are why this robot exists. His design and software are his own.

Built one, or stuck? [Open an issue](https://github.com/jon-lange/clank-bot/issues), with a picture.

## License

[Apache 2.0](LICENSE). The name listener is from k2-fsa, the face finder is SeetaFace and the font is Bricolage Grotesque; their licenses are beside them
in `crates/clank/assets`. Emoji come from Noto Emoji.
