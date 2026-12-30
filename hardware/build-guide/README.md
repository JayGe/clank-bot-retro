# Build guide

You have the parts and the printed pieces. This takes you from there to a finished Clank, one step at a time. You need no
experience.

**These steps are drafts.** The clips are made from the real part files, and nobody has finished this version yet. If a step is
wrong or unclear, [tell us](https://github.com/jon-lange/clank-bot/issues).

Still need the parts? See [parts, tools and printing](../README.md).

## Three rules

1. **6 volts goes to the motors only.** Never to the Pi, never to a power pin on the motor board.
2. **Unplug everything before you move a wire.**
3. **Follow the order.** Some screws cannot be reached later.

**Electronics on the table:** [1. Build the brain](#1-build-the-brain) · [2. Solder the pins on](#2-solder-the-pins-on) · [3. Wire the power socket](#3-wire-the-power-socket) · [4. Check the 6 volts](#4-check-the-6-volts) · [5. Plug in the motor board](#5-plug-in-the-motor-board) · [6. Try the motors on the table](#6-try-the-motors-on-the-table)

**The base and body:** [7. Melt in the brass inserts](#7-melt-in-the-brass-inserts) · [8. Weigh down the base](#8-weigh-down-the-base) · [9. Fit the speaker](#9-fit-the-speaker) · [10. Fit the ears and the fuse](#10-fit-the-ears-and-the-fuse) · [11. Fit the neck and turning motor](#11-fit-the-neck-and-turning-motor) · [12. Put the body together](#12-put-the-body-together) · [13. Bring the cables up the neck](#13-bring-the-cables-up-the-neck)

**The head:** [14. Fit the nodding motor](#14-fit-the-nodding-motor) · [15. Build up the head frame](#15-build-up-the-head-frame) · [16. Build the head front](#16-build-the-head-front) · [17. Join the head front to the frame](#17-join-the-head-front-to-the-frame) · [18. Plug in the head](#18-plug-in-the-head) · [19. Close him up](#19-close-him-up)

## 1. Build the brain

**You need:** Raspberry Pi 5, Active Cooler, memory card with the software on it, HyperPixel screen, Pi power supply.

![Build the brain](01-build-the-brain.gif)

1. Take the backing off the pads under the cooler.
2. Push both white pins down until they click.
3. Plug the small fan cable into the socket by the USB ports.
4. Slide in the card with his software, gold contacts facing the board.
5. Line up all 40 pins and press the screen on, gently and straight.
6. Connect power. Clank wakes up and shows you what is missing.

> Put the software on the card first: [setup](../../docs/setup.md). Leave the power off until the last picture.

## 2. Solder the pins on

**You need:** Motor board (ItsyBitsy), its two pin rows, breadboard, soldering iron, solder.

![Solder the pins on](02-solder-the-pins-on.gif)

1. Push both pin rows into a breadboard, long side down.
2. Lay the board on the short pins, parts facing up.
3. Hold the tip on the pin and its ring for two seconds.
4. Feed in a little solder until it makes a small shiny cone.
5. Do the corners first, then all 28. Let each one cool.
6. No solder may touch two pins. If it does, melt it and wipe it away.

> The tip is about 350 °C. Put the iron back in its stand every time, and open a window.

## 3. Wire the power socket

**You need:** Power socket and its printed plate, 3 A fuse holder, red and black wire, heat-shrink, soldering iron, multimeter.

![Wire the power socket](03-wire-the-power-socket.gif)

1. Push the socket through its plate and screw the nut on the back.
2. Find plus: it is the tab that beeps with the pin in the middle.
3. Slide heat-shrink onto the wires first. Then solder red to plus.
4. Slide the tubing over each joint and warm it until it grips.
5. Put the 3 A fuse into the red wire, before anything else.
6. Split both wires in two: one red and one black for each motor.
7. Two more thin black wires: one for G, one for the button.

> Slide the tubing on before you solder. It does not fit over the joint afterwards. The adapter stays unplugged.

## 4. Check the 6 volts

**You need:** Multimeter, 6 V adapter, the wires from step 3.

![Check the 6 volts](04-check-the-6-volts.gif)

1. Unplug everything. Turn the dial to beep.
2. Touch both ends. It must stay silent: a beep means a short circuit.
3. Turn the dial to V with the straight line.
4. Plug in only the 6 V adapter. No motors yet.
5. About 6.0 is right. Above 6.3, stop: do not use that adapter.
6. A minus sign means plus and minus are swapped. Fix that first.

> Do this before you connect a motor. A wrong adapter breaks both motors at once.

## 5. Plug in the motor board

**You need:** Motor board, thin jumper wires.

![Plug in the motor board](05-plug-in-the-motor-board.gif)

1. Hold it with the USB socket on your right.
2. Count along the row nearest you: BAT, G, USB, 13, 12, 11, 10, 9.
3. Minus goes on G. Check it twice: its neighbors carry power.
4. 11 is the button.
5. 10 is the nodding motor, in his head.
6. 9 is the turning motor, in his body.
7. Only thin signal wires and minus go here. Never the 6 volts.

> Count twice. One pin too far is a power pin.

## 6. Try the motors on the table

**You need:** Both motors, the wires from steps 3 and 5, Micro USB cable.

![Try the motors on the table](06-try-the-motors-on-the-table.gif)

1. Everything unplugged. Both motors bare: no arms on them yet.
2. Plus: socket, then fuse, then the red wire of both motors.
3. Minus: socket to the brown wire of both motors, and to G.
4. Orange is the signal: turning motor to 9, nodding motor to 10.
5. 6 volts goes to the motors only. Never to this board, never to the Pi.
6. Plug in USB, then the 6 V. Run the motor test.
7. Buzzing, hot or nothing? Pull the 6 V plug, then check each wire.

> Stop the software first: `sudo systemctl stop clank`. Then run `target/release/clank motors try`. Fingers away from the gears.

## 7. Melt in the brass inserts

**You need:** 16 M3 brass inserts up to 4 mm long, 9 M2.5 brass inserts (M2.5 x 3.5 x 4), soldering iron.

![Melt in the brass inserts](07-melt-in-the-brass-inserts.gif)

1. Stand an insert in its hole, narrow end down.
2. Iron at about 230 °C. Rest it on the brass. Do not push.
3. Stop when it is level. Let it cool before you touch it.
4. 16 big ones (M3): four each in body, crown, frame and head front.
5. 9 small ones (M2.5): four in the crown, four in the body, one in the neck.

> Try one in a spare print first. The model has 4.2 mm holes for M3 and 3.2 mm holes for M2.5, and inserts differ between sellers. In the body, two small ones hold the button plate and two hold the power socket plate. Two small holes in the crown stay empty.

## 8. Weigh down the base

**You need:** Foot, deck, 56 steel wheel weights, four M2.5 x 6 screws, eight rubber feet.

![Weigh down the base](08-weigh-down-the-base.gif)

1. Stick in 56 steel weights: two layers of 28. Shorter, wider ones? Two layers of as many as fit, 24 or more.
2. Lay the deck on top. If the steel can rattle, put strips of card on it first.
3. Screw it down: four M2.5 x 6 screws.
4. Turn it over and stick on eight rubber feet.

> Pack the steel tight, right up to the deck. It keeps him from tipping over.

## 9. Fit the speaker

**You need:** Speaker, its hood and clamp, foam tape, four M2.5 x 5 screws.

![Fit the speaker](09-fit-the-speaker.gif)

1. Screw the speaker hood down: two M2.5 x 5 screws.
2. Stick foam tape round its opening. Keep the speaker cone free.
3. Set the speaker against the foam, cone facing the slots.
4. Slide the clamp against its back and tighten its two screws.

> Nothing may touch the speaker cone.

## 10. Fit the ears and the fuse

**You need:** Sound board (reSpeaker Lite), its holder, fuse tray, the fuse from step 3, two M2 x 6 and two M2.5 x 6 screws, foam tape.

![Fit the ears and the fuse](10-fit-the-ears-and-the-fuse.gif)

1. Screw the sound board to its holder: two M2 x 6 screws.
2. Set it on the deck, with its microphones facing out.
3. Put the fuse tray on its foot. Two M2.5 x 6 screws hold both.
4. Stick the fuse on top with foam tape.
5. Push the speaker plug into its socket. It fits one way only.

> Before you give it power, check that no metal screw head touches a part or a solder point on the sound board. Use your smallest M2 heads here.
>
> Using a USB microphone and speaker for now? Skip the sound board and fit only the fuse tray.

## 11. Fit the neck and turning motor

**You need:** Crown, neck post, turning motor, its carrier and its arm, five M2.5 x 8 screws, a screwdriver with a shaft up to 4 mm.

![Fit the neck and turning motor](11-fit-the-neck-and-turning-motor.gif)

1. Turn the neck sideways and lower it into the crown.
2. Now turn it to face front. The crown holds it down.
3. Fit the stop screw (M2.5 x 8) from above, with a thin screwdriver.
4. Drop the motor into its carrier. No screws in its ears.
5. Screw its arm on, pointing to the front. Do not twist the motor.
6. Slide it into the crown and fix it with four M2.5 x 8 screws.

> Let the motor test put the motor in the middle before you fit the arm. After that, never twist it by hand.

## 12. Put the body together

**You need:** Body, button and its plate, power socket and its plate, crown, four crown sleeves, four M2.5 x 6 and four M3 x 12 screws.

![Put the body together](12-put-the-body-together.gif)

1. Push the button through its plate and tighten its nut.
2. Fit it from inside, pushing outward. Two M2.5 x 6 screws.
3. The power socket goes in from outside, wires first.
4. Set the crown on top. The neck faces the button side.
5. Slide a printed sleeve onto each of four M3 x 12 screws.
6. Push them in from below, sleeve and all, and tighten.

> **Never leave out the crown sleeves.** Without them the screws are 3 mm too long and push into the top of the crown.
>
> The upper button screw is hard to reach. You need a screwdriver shorter than 80 mm.

## 13. Bring the cables up the neck

**You need:** Neck cover, Pi power cable, sound cable, four thin wires, four M3 x 12 screws.

![Bring the cables up the neck](13-bring-the-cables-up-the-neck.gif)

1. Pi power cable: in at the low opening, then up through the crown.
2. Send the sound cable down: its small USB-C end goes into the base.
3. Then four thin wires: 6 V, minus, turn signal and button.
4. Slip the cables into the gap in the cover, then press it down.
5. Leave about 5 cm of loose cable, then turn the neck both ways.
6. Join the plugs in the base: sound USB, turning motor, button, power.
7. Close the base: four M3 x 12 screws from below.

> Everything unplugged. Mark both ends of each thin wire with tape before it goes in. Cover every 6 volt joint with heat-shrink.

## 14. Fit the nodding motor

**You need:** Nodding motor, its holder, its arm and its own bag of screws.

![Fit the nodding motor](14-fit-the-nodding-motor.gif)

1. Slide the second motor into its holder from the front, then across.
2. Two small screws from its own bag hold it by the ears.
3. Screw its arm on, pointing straight down. Do not twist it.
4. Push it sideways onto the neck. The arm drops into its slot.

> Same as the first motor: middle position first, then the arm, then no twisting.

## 15. Build up the head frame

**You need:** Head frame, motor board tray and its two bars, cable spool, eight M2.5 x 8, one M2.5 x 6 and one M2 x 12 screw, foam tape.

![Build up the head frame](15-build-up-the-head-frame.gif)

1. Bring the frame in from the front.
2. One M2.5 x 8 screw on the free side: he nods on this.
3. Two M2.5 x 8 screws fix it to the motor holder.
4. Cable spool in front: one M2.5 x 8 in its lower hole.
5. Motor board tray behind: one M2 x 12 through its long arm into the spool, one M2.5 x 6 in its lower hole.
6. Motor board on foam tape, pins forward. Two bars and four M2.5 x 8 hold it down.
7. Push the wires onto the pins now: G, 11, 10 and 9 (see step 5).

> The holes for the bars and the spool are drawn, not yet tried on real parts.
>
> Printed the tray before 30 December? The lower screw's head may sit on its lip. Cut a 6 mm wide gap in the lip above that hole.

## 16. Build the head front

**You need:** Head front, the Pi and screen from step 1, camera, 300 mm camera cable, four [Pi feet](../README.md#pi-feet) of the right height, four M2 x 6 and four M2.5 x 8 screws.

![Build the head front](16-build-the-head-front.gif)

1. Pull the screen off the Pi again. Lower it in, right edge first.
2. Camera over its hole: four M2 x 6 screws. Not too tight.
3. Plug the camera cable into the Pi now. You cannot reach it later.
4. Press the Pi onto the screen, all 40 pins at once.
5. Other end into the camera: slide it in, then close the clip.
6. All 40 pins in? Then all four posts of the screen must touch the Pi's board. If you see daylight, stop and measure.
7. Set a foot on each corner hole of the Pi, small round pad down. Fix each one with an M2.5 x 8, down into the screen's post.
8. Before you tighten them, turn the arms, seen from the back with his top up: top left points down, bottom left up, bottom right outward to the right, top right down and slightly left.

> Feel for at least 6 turns in each post. Do not force it further. If a screw gets stiff sooner, stop: put M3 washers under its head, as in [the measuring table](../README.md#before-the-big-plates).
>
> The clip does not show the feet yet. Power off, and hold the screen by its edges. The camera cable pulls out only after you lift its clip.

## 17. Join the head front to the frame

**You need:** Four M3 x 12 and four M2.5 x 6 screws.

![Join the head front to the frame](17-join-the-head-front-to-the-frame.gif)

1. Hold the front close and coil the spare cable on the spool.
2. Push the front straight on by hand. No cable may get pinched.
3. No screws yet: the frame must touch all four columns of the front. If it rocks or stands off, the feet are too tall. Take the next number up.
4. Upper right screw hole: the motor board bar beside it is in the way. Take out the bar's screws and lift it off.
5. Four M3 x 12 screws hold the front. One goes through the motor board tray, one through the motor holder. Then put the bar back.
6. A foot does not reach the frame? Put an M3 washer in the gap.
7. Four M2.5 x 6 screws go through the sunk holes into the Pi's feet. Tighten them a little each. Feet with 4 or 5 grooves: M2.5 x 5.

> **Never pull a gap closed with the screws.** That would press on the glass or bend the Pi.
>
> The foot screw just under the motor board tray may catch on its edge. Loosen the tray's lower screw a little, then try again.
>
> **To open his head again:** take off the head back and the same motor board bar, then these eight screws. The front comes off with the screen, Pi and camera in it.
>
> The clip still shows the older long screws and loose spacers. Follow the text.
>
> Head of the upper right M3 screw wider than 6 mm? It touches a post of the motor board tray. Shave a little off that post.

## 18. Plug in the head

**You need:** Micro USB cable, the cables from the neck, the USB ear if your USB plugs are straight.

![Plug in the head](18-plug-in-the-head.gif)

1. Pi power goes in at the top edge, from above.
2. Micro USB into the motor board. Its other end goes to the Pi.
3. Straight plugs? First bring the motor board's and the sound board's cable out through the USB ear. Then click the ear on.
4. Both USB plugs go in at his left side: motor board and sound.
5. Nodding motor: orange to 10, red to 6 volts, brown to minus.
6. 6 volts must not touch the Pi or the motor board. Look once more.
7. Now switch him on and try everything before you close him up.

> He is still open here on purpose. Try the screen, camera, sound, button and both motors before step 19.
>
> The clip shows bent plugs. With the ear, always fit the ear first and pull the plugs before you take it off. Leave the cables loose: the plugs swing about 8 cm to each side when he turns.
>
> USB microphone and speaker for now? They take both sockets. Plug the motor board and one of them into a small USB hub outside.

## 19. Close him up

**You need:** Head back, two side caps, white lines and camera ring, four M3 x 12 screws, a little glue.

![Close him up](19-close-him-up.gif)

1. Put the back on. No cable may stick out.
2. Four M3 x 12 screws.
3. Click on the side caps. They pull off again for the card and USB. The USB ear stays on in place of the left cap.
4. Press the thin white lines into place with a little glue. Use no glue on the USB ear, so its line can move to the closed cap.
5. Plug him in and say: Hey Clank.

> If the back does not close by itself, a cable is in the way. Do not press.
