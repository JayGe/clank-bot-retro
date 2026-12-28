# Clank

A small desk robot with a face, a voice, opinions, and Grok Bots for staff. Written in Rust.

**Tested on a Mac only.** Nothing here has run on the real robot yet.

## Start it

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
and shows it. If he finds a smart speaker on your network, the AI is told only the type. `CLANK_RIVALS=off` stops
that. Memories are in `data/memory.json` and Bot jobs in `data/jobs.json`. Delete them while Clank is closed.

## Change it

Read `AGENTS.md`, then run `scripts/check.sh`.
