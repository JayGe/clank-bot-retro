# Connect a Grok Bot

Start Clank. In a second window, run this with your Bot's name:

```bash
cargo run --release -- connect chief of staff
```

It walks you through three steps and ends with a real test message to the Bot. Then just talk:

- **"Have my chief of staff find a dentist."** Clank passes it on and tells you when the answer comes.
- **"Put me through to my chief of staff."** Now what you say goes to that Bot, and Clank speaks its answers. Say
  "goodbye" to get Clank back. Start with his name, or ask "What do you see?", and Clank answers that one himself.

A Bot starts a new run for each message, so an answer takes as long as the Bot needs. It can ask you a question or put a
card on the screen, and its answer still arrives if Clank was restarted in between.

## A Bot for one person

Share Clank with your family, and keep your inbox to yourself. Say "Remember my face, I'm Sam", then write this in `.env`
for a Bot called inbox, and start Clank again:

```
GROK_BOT_INBOX_OWNER=Sam
```

Clank now uses that Bot, and tells what it says, only while he sees Sam. Its answers wait until Sam is back. A Bot without
an owner is for everyone.

This keeps things apart in a household. It isn't a lock: he may take someone who looks like Sam for Sam, and people in the
room hear what he says.

## What a Bot can and can't do

Bots answer through a public address that leads only to Clank's Bot tools, behind a key. With
[Tailscale](https://tailscale.com) signed in, that address stays the same. Otherwise `cloudflared` opens a new one each
time, and `clank link` shows it again.

- A Bot can never use the camera or the motors.
- A Bot can't switch the microphone on. He listens after an answer only if you had just asked that Bot something.
- All your Bots share that key. A Bot sees only the jobs you give it, but any of them can put a card on the screen.
