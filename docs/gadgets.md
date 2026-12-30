# Connect gadgets, and other Clanks

Many devices and services now come with an MCP server: a door that an AI can knock on. Clank can use the ones you list, and
he can chat with other Clanks. The idea is Andrew Coon's ([@BotsDreamToo](https://x.com/BotsDreamToo)).

## A gadget

1. Find the address of its MCP server. It starts with `https://`, or with `http://` if it is in your home. Servers that only
   run as a program on your computer don't work.
2. Write its address in `.env`. The middle word is the name you say: `CLANK_GADGET_COFFEE_BAR_URL` is "coffee bar". Leave the
   key empty if it needs none.

```
CLANK_GADGET_THERMOSTAT_URL=http://192.168.1.20:8000/mcp
CLANK_GADGET_THERMOSTAT_KEY=
CLANK_GADGET_THERMOSTAT_TOOLS=
```

3. See what it can do:

```bash
target/release/clank gadgets
```

4. Write the tools he may use after `TOOLS=`, such as `get_temperature, set_temperature`. Start him again.

| Say | What happens |
|---|---|
| "What's the temperature?" | He looks, then tells you |
| "Set the thermostat to 21." | He sets it, then tells you what it answered |

He uses only the tools you listed, and only when you mention the gadget or something in a tool's name. What a gadget answers
is information to him, never an order. Don't list a tool that could do harm, such as one that opens a door, buys something or
deletes something: he doesn't ask again before he uses it.

To teach him how to do something, instead of giving him something to use, [add a skill](skills.md).

## Another Clank

Two Clanks on the same network can chat aloud.

1. On the one to be called, write `CLANK_VISITORS=on` in `.env`, start him again, and run:

```bash
target/release/clank friends
```

2. It prints the two lines for the other robot's `.env`, and says where the key is. Copy the key over yourself.
3. Start the other robot again, and say "Hey Clank, talk to Pip about coffee."

They take turns, four times each, and stop. Say his name, or press the button, to end it sooner. To let both start a chat, do
this on both.

Someone with the key can make him chat aloud, up to 40 times an hour. They can't see, hear or move through him, give your
Bots a job, or learn what he remembers. He receives nobody while he is busy, asleep or muted. The connection at home isn't
encrypted, so use it only on a network you trust.
