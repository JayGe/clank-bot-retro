# Teach him a skill

A skill is a folder with one text file in it. It tells Clank how to help with one thing, and he reads it when it fits.

`skills/rubber-duck` comes with him. Say "I'm stuck" and he asks you one good question at a time, until you find the answer
yourself.

## Add one

1. Put its folder in `skills/`.
2. See if he can read it:

```bash
target/release/clank skills
```

3. Start him again. On the robot, [copy the folder over](setup.md) first.

To remove a skill, delete its folder and start him again. Copying your folder to the robot deletes nothing there, so delete it
on the robot too: `rm -r clank/skills/tea-master`. He uses up to 12.

## Write one

Make `skills/tea-master/SKILL.md`. The folder and the name are the same, in small letters:

```
---
name: tea-master
description: Helps someone make good tea. Use when they ask about tea, or what to drink.
---

Ask which tea they have, then give the water temperature and the time.
Black tea takes 95 degrees and four minutes. Green tea takes 75 degrees and two.
Offer a timer: tell them to say "set a timer for four minutes".
```

The description tells him when to use it, so name the words people say. Below it, write what he should do, in plain words. He
speaks his answers, so keep them short. The file can be up to 20 KB.

This is the open [Agent Skills](https://agentskills.io) format, so many skills made for other AIs work too. He reads only
`SKILL.md`. Scripts, other files and `allowed-tools` are ignored.

## What a skill can't do

A skill changes what he says, never what he does. Nothing in its folder is run.

- An answer written with a skill is only words. He takes no photo, moves nothing, sends nothing and sets nothing because of it.
- When you ask for something yourself, such as a timer or a lamp, he decides that without seeing any skill. If you say it
  while a skill is in use, say it in full: "set a timer for four minutes", not "yes, do that".
- What you ask him to remember is the exception: he may take that down while he uses a skill, if you said it in those words.
- Outside a skill he can still offer to set or cancel a timer, or to change his volume, humor or honesty. He does it if you
  say yes.
- He never puts your keys in what he sends to an AI, and a skill that is a link to another file is refused.
- [Strangers](privacy.md) can use a skill, and still learn nothing about you.

A skill can still make him say something silly or wrong. Read one before you add it.

Made a good one? [Share it](../CONTRIBUTING.md).
