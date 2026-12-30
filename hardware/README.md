# Build the robot

Everything needed to build one Clank, as of 29 December 2026. **Nobody has finished this version yet.** The first one is
being built now, so start with the small parts and measure the real ones.

About 124 mm wide and 185 mm tall. Black, with thin white trim.

1. [Buy the parts](#main-parts)
2. [Try the software on the table](#try-it-on-the-table-first)
3. [Print the small parts, then the robot](#print)
4. [Put it together](build-guide/README.md), step by step, with a short clip for each step

## Main parts

| Part | Need | Check |
|---|---|---|
| [Raspberry Pi 5](https://www.raspberrypi.com/products/raspberry-pi-5/), 4 GB | 1 | |
| [Raspberry Pi 27 W USB-C power supply](https://www.raspberrypi.com/products/27w-power-supply/) | 1 | |
| [Raspberry Pi 5 Active Cooler](https://www.raspberrypi.com/products/active-cooler/) | 1 | |
| MicroSD card, 32 GB or more | 1 | You also need a way to plug it into your computer |
| [Pimoroni HyperPixel 4.0 Square Touch](https://shop.pimoroni.com/products/hyperpixel-4-square), PIM470 | 1 | **"XP" on the back.** It uses every pin on the Pi, so no sound board or other add-on called a "HAT" fits. Not the smaller non-touch PIM475 |
| [Raspberry Pi Camera Module 3](https://www.raspberrypi.com/products/camera-module-3/) **Wide** | 1 | |
| [Raspberry Pi 5 camera cable](https://www.raspberrypi.com/products/camera-cable/), 300 mm | 1 | "Standard–Mini". The cable in the camera's box doesn't fit a Pi 5 |
| [Adafruit ItsyBitsy RP2040](https://www.adafruit.com/product/4888), 4888 | 1 | Runs the motors and button. Solder its pins on |
| USB-A to Micro USB **data** cable | 1 | For the ItsyBitsy |
| [Hiwonder LFD-01M servo](https://www.hiwonder.com/products/lfd-01m) | 2 | 180 degrees, metal gears. The LFD-01, without the M, has plastic gears. It is the same size and fits, but wears sooner |
| [Hiwonder 6 V 5 A adapter](https://www.hiwonder.com/products/power-adapter-6v-5a) | 1 | 5.5 x 2.1 mm plug. **Measure it first: under 6.3 V, center positive** |
| Panel power socket, 5.5 x 2.1 mm, MCM 52T9559 | 1 | 11.1 mm hole |
| Small 4 ohm 3 W speaker with a PH2.0 plug | 1 | |
| [reSpeaker Lite](https://www.seeedstudio.com/ReSpeaker-Lite-p-5928.html), 107990273 | 1 | **The USB version, without the XIAO ESP32S3.** Not the "2-Mics Pi HAT" |
| USB-A to USB-C **data** cable | 1 | For the reSpeaker. An ordinary straight plug fits with the [USB ear](#usb-ear) |
| [Inline fuse holder with a 3 A fuse](https://www.amazon.com/MGI-SpeedWare-Inline-Holder-Harness/dp/B0F3MF4JH1) | 1 | **Fit it before the motors ever run** |
| [Momentary push button](https://www.newark.com/mcm/26-720/product-range/dp/38C8810), Multicomp 26-720 | 1 | 12.5 mm hole. The body and button plate are drawn for this one |

**The reSpeaker sells out.** On 28 December 2026 one distributor quoted 39 days. Look at the delivery date before you pay. A
USB microphone and any speaker are enough to talk to Clank until it arrives. The kit with the XIAO ESP32S3 has the same
board, but needs [the USB firmware](https://wiki.seeedstudio.com/reSpeaker_usb_v3/) first.

### What it costs

**About $338 for the parts below**, before shipping and tax. Prices seen on 28 December 2026. The store is Micro Center,
where the number is its SKU. Its website said the screen, the camera and the servos were sold out or short, and they were on
the shelf, so go and look.

| Part | In the store | Online |
|---|---|---|
| Raspberry Pi 5, 4 GB | $109.99, 635656 | [$130.00](https://www.adafruit.com/product/5812) |
| HyperPixel 4.0 Square Touch | $77.99, 208686 | [$78.95](https://www.adafruit.com/product/4499) |
| Camera Module 3 Wide | $34.99, 531913 | [$38.50](https://www.pishop.us/product/raspberry-pi-camera-module-3-wide/) |
| Two servos | $9.98, 010744 | [$13.98](https://www.hiwonder.com/products/lfd-01m) |
| Power supply | $11.99, 620344 | [$14.04](https://www.adafruit.com/product/5814) |
| Active Cooler | $9.99, 620310 | [$13.50](https://www.adafruit.com/product/5815) |
| Camera cable, 300 mm | $2.99, 619916 | [$3.16](https://www.adafruit.com/product/5819) |
| ItsyBitsy RP2040 | $9.99, 269738 | [$9.95](https://www.adafruit.com/product/4888) |
| 6 V adapter | $8.99, 010918 | [$7.99](https://www.hiwonder.com/products/power-adapter-6v-5a) |
| MicroSD card, 64 GB | $12.99, 489922 | |
| Micro USB cable | $2.99, 422618 | |
| Speaker | $7.99, 714832 | |
| Power socket | $5.99, 764829 | |
| 22 gauge stranded wire | $5.99, 798009 | |
| reSpeaker Lite, USB version | | [$24.90](https://www.digikey.com/en/products/detail/seeed-technology-co-ltd/107990273/24814468) |

Not counted: the fuse holder, button, USB-C cable, small parts, tools and filament.

## Small parts

Every screw is a common size: M3 x 12, short M2.5 screws from a laptop screw assortment, and a few M2. Screw lengths come from
the computer model.

| Part | Need | Where |
|---|---|---|
| M3 x 12 screws, head up to 6.5 mm wide and 2.6 mm high | 16 | Crown 4, base 4, head front 4, head back 4 |
| M2.5 x 5 screws | 4 | Speaker hood 2, speaker clamp 2 |
| M2.5 x 6 screws | 15 | Deck 4, button plate 2, power socket plate 2, fuse tray 2, motor board tray 1, Pi feet to the frame 4. Feet with 4 or 5 grooves take x 5 instead |
| M2.5 x 8 screws | 17 | Turning motor carrier 4, neck stop 1, nod pivot 1, nodding motor holder 2, cable spool 1, motor board bars 4, Pi and screen 4 |
| M2 x 6 screws | 6 | Camera 4, reSpeaker 2 |
| M2 x 12 screw | 1 | Cable spool, through the motor board tray |
| M3 washers, about 0.5 mm thick | up to 4 | Only if your screen and Pi fall between two sizes of [Pi feet](#pi-feet), or a screen post has short thread |
| The motors' own screws | | In their bags |
| M3 heat-set inserts, up to 4 mm long | 16 | The model has 4.2 mm holes. Four each in body, crown, head frame and head front |
| M2.5 heat-set inserts, M2.5 x 3.5 x 4: 3.5 mm wide, 4 mm long | 9 | The model has 3.2 mm holes, the size printed on the bag of this kind. Wider M2.5 inserts are also sold and don't fit. Four in the crown, four in the body, one in the neck. Two small holes in the crown stay empty. **Try one in a spare print first** |
| Stick-on **steel** wheel weights, 7 g, up to 19 x 12 mm or about 15 x 17 mm | 56 | Base, two layers, **packed tight up to the deck**. Two stacked weights may be 8 mm high at most, sticky tape included. Of the 15 x 17 mm kind, 24 to 28 fit in each layer. They stop Clank tipping and hold the deck up |
| Rubber feet, 10 x 2.5 mm | 8 | Under the base |
| Foam tape | 1 roll | Speaker, motor board, and the fuse on its tray |
| Jumper wires, socket on one end and pin on the other | 4 | From the motor board to G, 9, 10 and 11 |
| Small 2-pin and 3-pin wire connectors | 1 set | The motors and base wiring, so the base can come off again. The 3-pin ones must match your motors' plugs |
| Thin **stranded** wire, 26 or 28 gauge, four colors | 1 set | Button and signal wires. Not for 6 V |
| A little plastic glue | 1 | The white lines |
| USB data cables with a bent USB-A plug | 2, only for the closed left cap | Not needed with the [USB ear](#usb-ear). One to Micro USB for the motor board, one to USB-C for the sound board. Hold the plug with the USB symbol facing you and the tip up: the cable must leave to the left. There is only 13 mm of room under the side cap, so a separate adapter does not fit |
| 22 gauge **stranded** wire, about 25 ft | 1 roll | 6 V and minus, also up the neck. Solid wire can break where the head moves |
| Heat-shrink tubing, 1/8 and 3/16 inch | 1 pack each | Every joint. With one color of wire, mark minus with black |

M2.5 screw heads may be up to 5.5 mm wide. Use the flattest ones for the motor board bars, the deck and the Pi feet: they fit up to
about 1.5 mm high there.

## Tools and filament

| What | For |
|---|---|
| 3D printer with a 256 x 256 mm bed | Made for a Bambu P1S |
| Black PETG, one 1 kg roll | The robot needs about 345 g, the test pieces about 95 g more, two USB ears 10 g |
| White PETG, a few grams | The thin lines |
| Soldering iron and solder | Motor board pins, power wires, and melting in the inserts. The solder must say rosin core or flux core, for electronics, about 0.8 mm (.031 inch). The coil that comes with an iron may have no flux inside |
| Multimeter | **Not optional.** You check the motor power before you plug anything in |
| Breadboard | Holds the motor board's pins straight while you solder |
| Screwdrivers, side cutters, wire stripper | One thin enough for a 4 mm hole, and one shorter than 80 mm |

## Try it on the table first

Steps 1 to 4 of the [build guide](build-guide/README.md) need no printed parts: cooler, software, camera, then screen. Keep
that order, because the screen covers the sockets under it. In the `clank` folder on the Pi, `sudo systemctl stop clank`
and then `target/release/clank check` tests each part and says in plain words what is missing. **Leave the servos
unplugged** until the motor power has been measured.

## Wiring

**Never connect the 6 V motor supply to the Pi or to a power pin on the ItsyBitsy.** They share only ground. The Pi has its own power supply.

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

> **Don't print the head front, head frame, head back or Pi feet yet.** On the real screen the Pi sits about 10 mm lower than in the model, so it does not fit. A corrected head is on its way.

For a Bambu P1S with a 0.4 mm nozzle, in PETG. PLA is fine for trying the fit, but it can soften near the warm Pi and
motors, so don't build the robot from it. Any printer with a bed that large can use the same files.

1. **First:** the plate in `print/0-start-here/`, in black. About 1 h 40 and 32 g. These nine small parts belong in the
   robot, so nothing is wasted if they fit. Printed before 29 December? Print the neck cover again: it now has a gap at the
   back, so the cables slip in from the side. Motor board tray printed before 30 December? You can keep it: see step 19
   of the build guide. Try the servos, the motor board, the sound board, the speaker, the button and the
   power socket in them.
2. **After you have measured the parts:** the five plates in `print/2-robot/`. About 13 and a half hours and 345 g together. Delete
   the small parts you already have from plates 2, 3 and 4.
3. **For ordinary straight USB plugs:** the [USB ear](#usb-ear) in `print/3-usb-ear/`, in black. Measure your plugs first.

Rather not risk a big part? `print/1-fit-test/` has cheap test pieces of the screen window, the neck and the openings.
Its second plate repeats the nine small parts from step 1, so delete those if you have them.

| Plate | Time | PETG | Has holes for M2.5 inserts |
|---|---|---|---|
| `0-start-here/plate-1` | 1 h 36 | 32 g | No |
| `1-fit-test/plate-1` | 2 h 25 | 48 g | Yes: the power opening test |
| `1-fit-test/plate-2` | 2 h 26 | 54 g | Yes: the neck test |
| `2-robot/plate-1` | 4 h 24 | 122 g | Yes: the body |
| `2-robot/plate-2` | 4 h 10 | 105 g | Yes: the crown |
| `2-robot/plate-3` | 3 h 37 | 97 g | Yes: the neck post |
| `2-robot/plate-4` | 51 min | 16 g | No |
| `2-robot/plate-5`, white | 16 min | 5 g | No |
| `3-usb-ear/plate-1`, two ears | 33 min | 10 g | No |

Print the parts with M2.5 holes only after one of your M2.5 inserts has held in a 3.2 mm test hole. Plates downloaded before
30 December 2026 have 4 mm holes, which are too wide for these inserts.

### Pi feet

Four small feet join the Pi to the head frame. They come in five heights, because nobody has measured a real screen and Pi
together yet. Press the Pi all the way onto the screen, cooler fitted. Then measure **from the front of the glass to the back
of the Pi's board**, at the board's edge.

| Glass to back of board | 24.5 mm | 25.5 mm | 26.5 mm | 27.5 mm | 28.5 mm |
|---|---|---|---|---|---|
| Grooves on the end of the foot | 1 | 2 | 3 | 4 | 5 |

- The model has 25.5 mm. Robot plate 3 has the four feet for that. All five sizes are on `1-fit-test/plate-1`.
- In between, such as 26 mm? Take the next number up and put one M3 washer between each foot and the frame.
- Feet that are too tall press the glass against the front. Never pull a gap closed with the screws.
- Under 24.7 mm the USB plugs touch the left cap. Under 24.5 or over 28.5 mm, none of these feet fit.
- With 4 or 5 grooves, use M2.5 x 5 screws from the frame into the feet. An x 6 comes too close to the Pi.
- Under the head of an M2.5 x 8, feet with 5 grooves have no room for a washer.
- First drive an M2.5 x 6 into a foot you don't need. If it splits, open the holes with a 2.2 mm drill.

### USB ear

The closed left cap has room only for bent USB plugs. The USB ear takes its place and lets ordinary straight plugs out at his
left side. It uses the same opening, so you can swap the caps later.

![The USB ear, drawn in blue, with two straight plugs](pictures/usb_ear.png)

- It reaches two of the Pi's four USB sockets: the pair beside the network socket.
- Two plugs of up to 16 x 8 mm should fit together. With an 18 x 9 mm plug, expect only one.
- Need more? Use a small USB hub outside.
- Cables that start inside his head also come out here, beside the plugs. There is about 5 mm for them. Two thin ones should
  fit one above the other, but nobody has tried it.
- The plate holds two ears. The second is a spare, and it gives the thin hooks time to cool.

**Before every plate**
1. Dry the filament as its maker says. Wash the textured plate with dish soap and touch only its edges.
2. Open the file as a project, on an empty plate. **Never choose "import geometry only"**: that removes the support, and
   parts of the head would be printed in the air.
3. Choose the P1S with a 0.4 mm nozzle, the Textured PEI plate and your PETG. Then slice.
4. Look at the preview. Both fit-test plates and robot plates 1, 2 and 4 must show support. If one doesn't, stop. The start
   plate, robot plates 3 and 5 and the USB ear need none.
5. Switch on bed leveling and watch the first three layers. Stop if a line curls or drags.
6. Look again now and then. Loose threads or a part that moved: press Stop.
7. Let the plate cool before you take the parts off.

Don't lift or push Clank by his head. The joint inside it is his weakest place.

### Before the big plates

Measure these:

| Measure | Because |
|---|---|
| Servo and its horn | The holders were drawn around an MG90S. An LFD-01 fits them. The arm that comes with it has not been checked in the neck |
| Screen and Pi pressed together: front of the glass to the back of the Pi's board | It picks your [Pi feet](#pi-feet). The model has 25.5 mm. Under 24.7 mm, the USB plugs touch the left cap or the ear |
| The four posts behind the screen, all 40 pins fully in | All four must touch the Pi's board, in line with its corner holes. If you see daylight, don't screw it together: the screws would bend the Pi |
| Thread in the posts behind the screen: turn an M2.5 x 8 in by hand and count the turns | It needs 6 turns, 2.7 mm. Stop there: how deep the thread goes is not known. If it stops sooner, put one M3 washer under the screw's head for each missing turn. Under 4 turns, stop and ask |
| Screen weight | At 165 g, fast nods are too much for the servo. The software moves gently because of this |
| ItsyBitsy with its pins and plugs | Its tray is a close fit |
| Power socket nut and depth, fuse holder | Taken from listings |
| Button | Taken from [the maker's drawing](https://www.farnell.com/datasheets/2329695.pdf), except the nut |
| Your USB plugs: width and thickness. Then push two into the pair beside the network socket | The USB ear was drawn for 16 x 8 mm. The distance between the sockets is a guess |

## Put it together

Follow the [build guide](build-guide/README.md). It has 22 steps, each with a short clip, the parts you need and what to
watch out for. The order matters: some screws cannot be reached later.

`design/` holds the 3D model and `pictures/` shows the result.

![The inside of the head, from the back](pictures/inside_back.png)
