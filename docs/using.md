# Talk to him

Say "Hey Clank" and carry on. He listens a few seconds more after each answer.

| Say | What happens |
|---|---|
| "Hey Clank, what's on my desk?" | He takes a photo, shows it and answers |
| "Hey Clank, stop." | His name interrupts him while he talks |
| "Remind me at three to call the dentist." | Timers ring without internet, and survive a restart |
| "Set your humor to 60." | So do honesty and volume, from 0 to 100. A nod to TARS |
| "Switch to Claude." | Or to Grok or ChatGPT. He stays himself, with the same voice and memories |
| "Ask ChatGPT if tea is better than coffee." | He passes on its answer |
| "Put me through to Claude." | You talk to that AI itself, until you say "goodbye" |
| "Good night." | He sleeps, shows the time and keeps your messages until you talk to him |
| "Turn yourself off", then "yes" | He shuts down |

Your Grok Bots work the same way: [connect one](grok-bots.md).

## Buttons and keys

| On the robot | What it does |
|---|---|
| Press the button | Talk. Press again to finish early, or to interrupt |
| Hold the button | Microphone off or on |
| Touch the screen | Put a card away. Otherwise the same as the button |

| On a Mac | What it does |
|---|---|
| Space, or click | Talk. Press again to finish early, or to interrupt |
| M | Microphone off or on |
| Arrows | Move the head |
| C | Clear the card or photo |
| Esc | Quit |

## Notifications

**From your iPhone,** over Bluetooth, with no app and no cloud. Run this on the robot and follow it:

```bash
target/release/clank phone
```

He then shows each new notification, silently. Think about who can see your desk: that includes messages and codes. Stop
it with **Forget This Device** on the iPhone. Android isn't supported.

**From any program on the same computer:**

```bash
target/release/clank notify "Laundry" "The machine is done."
```

Add `loud` at the end and he reads it aloud. Programs can also post to him:

```bash
curl http://127.0.0.1:8765/notify --json '{"title": "Laundry", "text": "Done.", "aloud": true}'
```

## Settings

They are all in `.env`, each with an explanation. Two worth knowing:

- `CLANK_QUIET=22:30-07:00` lets him sleep at night. He keeps your messages until morning.
- The `CLANK_OWN` lines connect your own AI server, such as Ollama or LM Studio.
