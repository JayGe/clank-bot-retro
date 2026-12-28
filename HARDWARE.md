# Clank hardware

Everything needed to build one Clank, as of 28 December 2026. **Nobody has built this version yet.** It has been checked
in a computer model only, so start with the fit test and measure the real parts.

About 124 mm wide and 185 mm tall. Black, with thin white trim.

## Main parts

| Part | Need | Check |
|---|---|---|
| Raspberry Pi 5, 4 GB | 1 | |
| Raspberry Pi 27 W USB-C power supply | 1 | |
| Raspberry Pi 5 Active Cooler | 1 | |
| MicroSD card, 32 GB or more | 1 | |
| [Pimoroni HyperPixel 4.0 Square Touch](https://www.microcenter.com/product/631631/pimoroni-hyperpixel-40-square-touch-display-for-raspberry-pi), PIM470 | 1 | **"XP" on the back.** It uses every pin on the Pi, so everything else is USB |
| Raspberry Pi Camera Module 3 **Wide** | 1 | |
| Raspberry Pi 5 camera cable, 300 mm | 1 | |
| [Adafruit ItsyBitsy RP2040](https://learn.adafruit.com/adafruit-itsybitsy-rp2040/pinouts), 4888 | 1 | Runs the motors and button. Solder its pins on |
| USB-A to Micro USB **data** cable | 1 | For the ItsyBitsy |
| [Hiwonder LFD-01M servo](https://www.hiwonder.com/products/lfd-01m) | 2 | 180 degrees |
| [Hiwonder 6 V 5 A adapter](https://www.hiwonder.com/products/power-adapter-6v-5a) | 1 | 5.5 x 2.1 mm plug. **Measure it first: under 6.3 V, center positive** |
| Panel power socket, 5.5 x 2.1 mm, MCM 52T9559 | 1 | 11.1 mm hole |
| Small 4 ohm 3 W speaker with a PH2.0 plug | 1 | |
| [reSpeaker Lite](https://www.seeedstudio.com/ReSpeaker-Lite-p-5928.html), 107990273 | 1 | **The USB version, without the XIAO ESP32S3** |
| USB-A to right-angle USB-C **data** cable | 1 | For the reSpeaker |
| [Inline fuse holder with a 3 A fuse](https://www.amazon.com/MGI-SpeedWare-Inline-Holder-Harness/dp/B0F3MF4JH1) | 1 | **Fit it before the motors ever run** |
| Momentary push button for a 7 mm hole, orange | 1 | **Normally open.** Up to 19 mm deep |

A USB microphone and any speaker are enough to talk to Clank until the reSpeaker arrives.

## Still to buy

These were not in the Micro Center order: the **reSpeaker**, its **USB-C cable**, the **fuse holder**, the **push
button**, heat-shrink tubing, and the small parts below.

## Small parts

Screw lengths come from the computer model and are being corrected, so buy an assortment.

| Part | Need | Where |
|---|---|---|
| M3 x 8 button head screws | 10 | Base, neck cover, head |
| M3 x 12 button head screws | 6 | Head |
| M2.5 screws, assorted 5 to 12 mm | 30 | Most inside parts |
| M2.5 x 18 and x 22 screws | 3 and 1 | Pi and screen |
| M2 x 6 screws for plastic | 6 | Camera 4, reSpeaker 2 |
| M3 heat-set inserts, up to 4 mm long | 16 | Follow the seller's hole size. The model has 4 mm holes |
| M2.5 heat-set inserts, up to 4 mm long, one up to 3 mm | 9 | Same |
| Stick-on **steel** wheel weights, 7 g, up to 19 x 12 x 3.9 mm | 56 | Base, two layers. They keep Clank from tipping |
| Rubber feet, 10 x 2.5 mm | 8 | Under the base |
| Foam, 1 mm | 1 sheet | Speaker, motor board, over the steel |
| Zip ties, up to 3.5 mm wide | 2 | Fuse |
| Thin wire and heat-shrink tubing | | Motor power, neck and button |

## Wiring

**Never connect the 6 V motor supply to the Pi or to a power pin on the ItsyBitsy.** They share only ground.

| From | To |
|---|---|
| Power socket, plus | Fuse, then both servos' plus wires |
| Power socket, minus | Both servos' minus wires, the button, and ItsyBitsy **G** |
| ItsyBitsy **D9** | Turning servo signal, in the base |
| ItsyBitsy **D10** | Nodding servo signal, in the head |
| ItsyBitsy **D11** | Button. Its other side goes to minus |
| ItsyBitsy USB | Pi USB |
| reSpeaker USB | Pi USB |
| Speaker | reSpeaker speaker socket |

Four thin wires pass through the neck to the head: 6 V, minus, the turning signal and the button. The Pi's own power
cable and the reSpeaker's USB cable pass through it too.

Servo wire colors differ between makers. Check yours before connecting them.

**Before the first power-up**
1. Everything unplugged, measure between plus and minus at the servos. It must not be a short circuit.
2. Plug in the 6 V adapter without the servos. Check the voltage and which wire is plus.
3. Connect the servos with the horns off, so nothing can jam.

## Print

For a Bambu P1S with a 0.4 mm nozzle, in PETG.

1. **Now:** both plates in `print/1-fit-test/`.
2. **Not yet:** the robot itself. The check found a cable spool without its screw holes and a few weak screw holes. The
   corrected plates will go in `print/2-robot/`.

Measure these while you wait:

| Measure | Because |
|---|---|
| Servo and its horn | The holders were drawn around an MG90S, not the LFD-01M. The LFD-01M is listed as [22.3 x 12 x 23.2 mm](https://openelab.io/products/lfd-01m-servo) |
| Gap between the Pi and the screen, cooler fitted | At 15 mm or less, parts touch |
| Screen weight | At 165 g, fast nods are too much for the servo. The software moves gently because of this |
| ItsyBitsy with its pins and plugs | Its tray is a close fit |
| Power socket nut and depth, fuse holder, button | Taken from listings |
| The three USB plugs on the Pi and reSpeaker | Drawn right-angled, with guessed sizes |

## Put it together

A first draft from the computer model. Nobody has tried this order yet.

1. Melt in all the inserts.
2. Stick the steel into the foot, screw on the deck and add the rubber feet.
3. Fit the speaker with its hood and clamp.
4. Fit the reSpeaker to its holder, then the fuse tray and fuse.
5. Fit one servo to the turning carrier, and the carrier to the crown.
6. Fit the horns to the neck post, center the servo and seat the post.
7. Feed the cables through the neck and press in the joint cover.
8. Fit the button plate and socket plate to the body, then the crown.
9. Connect the base wiring and screw on the foot.
10. Fit the other servo and its mount to the head frame, and join it to the neck post.
11. Fit the cable spool, motor board tray, spacers, Pi and screen.
12. Fit the camera to the head front and wind its cable on the spool.
13. Screw the frame into the head front. Connect everything and test it.
14. Fit the head back, side caps and white pieces.

`design/` holds the 3D model, before those corrections, and `pictures/` shows the result.

![Clank](pictures/clank.png)
