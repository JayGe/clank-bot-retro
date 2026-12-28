# Clank software

Clank listens, thinks, talks, looks at things and shows notifications. This version runs on a Mac and
draws the robot in a window. The same program is meant to run on the robot's Raspberry Pi later.

**Tested on a computer only.** Nothing here has run on the real robot yet.

## Start it

You need a Mac and [uv](https://docs.astral.sh/uv/). In this folder:

```bash
uv run clank
```

The first start downloads the speech files (about 210 MB). macOS will ask to use the microphone, and the
camera the first time Clank looks at something.

| Key | What it does |
|---|---|
| Space, or click | Talk. Press again to finish early, or to interrupt Clank |
| M | Turn the microphone off or on |
| Arrows | Move the head |
| C | Clear the card or photo |
| Esc | Quit |

Without an AI key, Clank runs in demo mode: it repeats what it heard and can take a photo.

## Give it a brain

Copy `.env.example` to `.env`, then add your own key. For Grok, create one at https://console.x.ai.
Change `CLANK_AI` to `openai` or `claude` to use another provider.

## Change its character

Edit `character.md` in plain words and restart. The same character and memories are used with every AI.

Clank takes offence at other assistants. It reacts when you mention one, when the camera sees one, and when a
smart speaker announces itself on your home network. Set `CLANK_RIVALS=off` in `.env` to stop the network part.

## Change its voice

With a Grok key, Clank speaks with Grok's voice, whichever AI is answering. Set `CLANK_VOICE` in `.env` to
another name, such as `luna`, `sal`, `rex`, `leo` or `eve`. Use `local` for the simpler voice on this computer,
which also takes over when Grok's voice can't be reached.

## Connect your Grok Bots

**Clank to a Bot.** Ask the Bot: "Make a routine with a webhook trigger. Do the task in the request, then follow
its how_to_answer." Open the routine and copy its URL and key into `.env`:

```
GROK_BOT_FINANCE_URL=
GROK_BOT_FINANCE_KEY=
```

The middle word is the Bot's name. Add a pair for each Bot.

**A Bot back to Clank.** Grok needs a public address to reach your computer. While Clank runs, open one:

```bash
cloudflared tunnel --url http://127.0.0.1:8766
```

Then copy Clank's key:

```bash
uv run clank --link-key
```

In the Grok desktop app choose Connect apps, Add a custom connector, Remote HTTPS. The server URL is the printed
address followed by `/mcp`. Add an HTTP header named `Authorization` and paste the key as its value.

Bots can only answer a job, show a card and ask for Clank's status. They cannot use the camera or microphone.
The address changes each time you restart the tunnel. Anyone with the key can put messages on Clank's screen.

## Privacy

Your voice is turned into text on this computer. The text, recent conversation, what Clank remembers and any
photo it takes are sent to the AI provider you chose. With Grok's voice, every reply is also sent to xAI to be spoken. It takes a photo only when a question needs one, and shows
it on screen. Jobs you pass on go to that Grok Bot. If it finds a smart speaker, the AI is told only the type.

Memories and the last 40 messages are in `data/memory.json`. Delete that file while Clank is closed to make it
forget everything.

## Tests

```bash
uv run pytest
```
