# Clank

A small desk robot you build at home. He has a face, a voice and strong opinions, and your Grok Bots work for him.

![Clank, a small black desk robot with a square screen for a face](hardware/pictures/clank.png)

Ask him something and he answers out loud. Hold up a mug and ask what it is. Tell him to have your Bot check your
email, or say "put me through to my chief of staff" and talk to that Bot yourself.

| Works today | Still to prove |
|---|---|
| Talking, seeing, remembering, on a Mac | Anything on the real robot |
| Grok Bots, against a pretend Bot over real connections | A long run with a real Bot |
| The motor program, in an emulated chip | The real motors and their strength |
| The design, in a computer model | How the real parts fit |

## Try him on a Mac

You need [Rust](https://rustup.rs) and CMake.

```bash
git clone https://github.com/jon-lange/clank-bot && cd clank-bot
cp .env.example .env
cargo run --release
```

Add your own key to `.env`: Grok, OpenAI or Claude. Without one he runs as a demo. His character and memories stay the
same whichever you pick. To change who he is, edit `character.md`.

| Key | What it does |
|---|---|
| Space, or click | Talk. Press again to finish early, or to interrupt |
| M | Microphone off or on |
| Arrows | Move the head |
| C | Clear the card or photo |
| Esc | Quit |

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
time, and `clank link` shows it again. Bots can never use the camera, microphone or motors.

## Build the robot

[What to buy, wire and print](hardware/README.md). Then:

1. Install **Raspberry Pi OS Lite (64-bit)** with Raspberry Pi Imager. In its settings, add your Wi-Fi and switch on SSH.
2. Put the program on the motor board: hold **BOOT**, tap **RESET**, let go, and copy `firmware/clank-motors.uf2` onto
   the drive called RPI-RP2.
3. Copy this folder to the Pi, with your `.env`, and set it up:

```bash
rsync -a --exclude target --exclude node_modules --exclude data --exclude .git ./ clank@clank.local:clank/
```

```bash
ssh -t clank@clank.local 'cd clank && deploy/setup.sh && sudo reboot'
```

Clank starts by himself. To test every part, stop him first with `sudo systemctl stop clank`, then run
`target/release/clank check` and `target/release/clank motors try`. `journalctl -u clank -n 50` shows what went wrong.

| On the robot | What it does |
|---|---|
| Press the button | Talk. Press again to finish early, or to interrupt |
| Hold the button | Microphone off or on |
| Touch the screen | Put a card away. Otherwise the same as the button |

**The screen stays black?** Its maker says it is [not fully compatible with recent Raspberry Pi OS versions](https://shop.pimoroni.com/products/hyperpixel-4-square)
yet. The setup saves your old settings in `/boot/firmware/config.txt.before-clank`.

## Privacy

- Your speech becomes text on your own computer. The text, recent conversation, memories and any photo go to the AI you
  chose. With a Grok voice, the replies go to xAI to be spoken.
- He takes a photo only when a question needs one, and shows it to you.
- On the robot, the camera also looks for your face while you talk, so he can turn to you. The screen says **Camera on**,
  and those pictures are never kept or sent. `CLANK_FOLLOW=off` stops it.
- He looks for smart speakers on your network, to be jealous of. The AI is told only the type. `CLANK_RIVALS=off` stops it.
- Memories and Bot jobs are in `data/`. Delete them while he is closed.

## Find your way

| Folder | What is in it |
|---|---|
| `crates/clank` | The robot's software, one folder per feature |
| `crates/clank-motion` | How the head moves and where it must stop, shared with the motor board |
| `firmware` | The motor board's program, and an emulated chip to test it on |
| `hardware` | Parts, wiring, 3D model and print files |
| `deploy` | Setup for the Raspberry Pi |

To change something, read [AGENTS.md](AGENTS.md) and run `scripts/check.sh`.

## License

[Apache 2.0](LICENSE). The face finder is SeetaFace and the font is Bricolage Grotesque; their licenses are beside them
in `crates/clank/assets`.
