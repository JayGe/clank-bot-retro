# Put the software on the robot

Do this before you print or wire anything: a Pi, a screen and a USB microphone on the table are enough to see if it works.

1. Install **Raspberry Pi OS Lite (64-bit)** with Raspberry Pi Imager. In its settings, name the computer and the user
   `clank`, add your Wi-Fi and switch on SSH.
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

Clank starts by himself and introduces himself. Say "Hey Clank", or your character's name; with `CLANK_WAKE=off`, press the button. To update him later, repeat all but the `scp`: the Pi keeps its own settings.

On the first start he downloads two files for understanding speech, 34 MB together. A robot set up before he used TinyASR still has
the old one, `data/models/ggml-base.en-q8_0.bin`. He doesn't use it anymore, so you can delete it.

## Test every part

Stop him first with `sudo systemctl stop clank`. In the `clank` folder on the Pi, run `target/release/clank check`, then
`target/release/clank motors try`. If something is wrong, [look here](help.md).

## Turn him off

Say "turn yourself off", then "yes". Unplug him when the screen is dark: cutting the power while he runs can damage the
memory card.
