# Give him a personality

A personality is one file in `characters/`. Copy `clank.md` and change it:

```
name: Pip
voice: eve
color: #6cc24a
humor: 60
honesty: 90

You are Pip, a small black desk robot...
```

Everything after the empty line is who he is, in plain words. The name he answers to, his voice, his color, his humor and
his honesty follow the file. A name of two syllables or more is heard best.

Pick him in `.env`:

```
CLANK_CHARACTER=pip
```

His memories stay when you switch the character or the AI. Clank, Juno and Pip are there to start from.

Made a good one? [Share it](../CONTRIBUTING.md).
