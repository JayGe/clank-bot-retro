# Clank

A small desk robot with a face, a voice, opinions, and Grok Bots for staff. Written in Rust.

**Used on a Mac only.** The Raspberry Pi steps below have not been tried on a real Pi yet.

## Start it on a Mac

You need a Mac, [Rust](https://rustup.rs) and CMake. In this folder:

```bash
cargo run --release
```

macOS asks to use the microphone, and the camera the first time Clank looks at something.

| Key | What it does |
|---|---|
| Space, or click | Talk. Press again to finish early, or to interrupt |
| M | Microphone off or on |
| Arrows | Move the head |
| C | Clear the card or photo |
| Esc | Quit |

## Give it a brain

Copy `.env.example` to `.env` and add your own key. `CLANK_AI` picks `grok`, `openai` or `claude`. Clank keeps
the same character and memories with all three. Edit `character.md` to change who he is.

## Put it on the robot

1. Install **Raspberry Pi OS Lite (64-bit)** with Raspberry Pi Imager. In its settings, add your Wi-Fi and switch on SSH.
2. Put the ItsyBitsy's program on it: hold **BOOT**, tap **RESET**, let go, and copy `motors/clank-motors.uf2` onto the
   drive called RPI-RP2.
3. From this folder on your Mac, copy Clank over. Use your own Pi name:

```bash
rsync -a --exclude target --exclude node_modules --exclude data ./ clank@clank.local:clank/
```

This copies your `.env` keys to your Pi too. Then, on the Pi:

```bash
cd clank && pi/setup.sh && sudo reboot
```

Clank starts by himself after the restart. The first build takes a while. Then check every part, with Clank stopped:

```bash
sudo systemctl stop clank && target/release/clank check
```

```bash
target/release/clank motors try
```

It says how to correct a motor that turns the wrong way. Start him again with `sudo systemctl start clank`. If something
is wrong, `journalctl -u clank -n 50` shows why.

| On the robot | What it does |
|---|---|
| Press the button | Talk. Press again to finish early, or to interrupt |
| Hold the button | Microphone off or on |
| Touch the screen | Put a card away. Otherwise the same as the button |

The head stops when the Pi goes quiet for half a second, and the motors relax after five. The motor board itself limits
the head to 60 degrees each way, 15 up and 8 down.

**The screen stays black?** Its maker says it is [not fully compatible with recent Raspberry Pi OS versions](https://shop.pimoroni.com/products/hyperpixel-4-square)
yet. The setup saves your old settings in `/boot/firmware/config.txt.before-clank`.

## Connect your Grok Bots

**1. Clank to a Bot.** Ask the Bot:

> Make a routine with a webhook trigger. Each request has a job, a task and how_to_answer. Do the task, then
> follow how_to_answer, using the clank connector.

Copy the routine's URL and key into `.env`. The middle word is the Bot's name. Add a pair for each Bot:

```
GROK_BOT_FINANCE_URL=
GROK_BOT_FINANCE_KEY=
```

**2. The Bot back to Clank.** Start Clank. In a second window, run this and follow what it prints:

```bash
cargo run --release -- link
```

It needs `cloudflared`, and opens a public address until you press Control-C. The address changes each time.
Anyone with the key can put messages on Clank's screen. Bots cannot use the camera, microphone or motors.

**3. Try it.**

```bash
cargo run --release -- bots try finance
```

Then just ask: "Have finance check what I spent this week." A Bot can show progress, ask you a question aloud, and
answer later, even if Clank was restarted in between. Clank stops waiting after a day.

## Privacy

Speech becomes text on this computer. The text, recent conversation, memories and any photo go to the AI you
chose. With Grok's voice, replies also go to xAI to be spoken. Clank takes a photo only when a question needs one,
and shows it. On the robot, the camera also watches for a face while you two are talking, so the head can
turn to you. The screen says **Camera on**, and those pictures are never kept or sent. `CLANK_FOLLOW=off` stops it. If he finds a smart speaker on your network, the AI is told only the type. `CLANK_RIVALS=off` stops
that. Memories are in `data/memory.json` and Bot jobs in `data/jobs.json`. Delete them while Clank is closed.

## Change it

Read `AGENTS.md`, then run `scripts/check.sh`. After changing `motors/` or `motion/`, run `scripts/motor-board.sh` to make
the new motor file and `scripts/check-motor-board.sh` to try it in an emulated chip (needs Node). Then run
`clank motors update` on the Pi and copy the file onto the board.

The face finder in `models/` is SeetaFace, under the license beside it.
