# Clank hardware

Everything needed to build one Clank. Links are examples found on 27 December 2026. Prices and stock were not
checked, and nobody has built a Clank with these exact parts yet. Check the **bold** detail on the page before you buy.

**Being redesigned, 27 December 2026:** Clank keeps the 4 inch screen but gets a much smaller body, about 125 x 105 x
158 mm. Do not print the arms, pods, body or head from `print/` until the new files replace them. Wait with the wheel
weights, the short USB cable and the servo extension too. The fit test is still fine to print.

## Order first

The printed parts are shaped around these, so measure them before printing the body, lid, neck and head.

| Part | Need | Example | Check |
|---|---|---|---|
| 4 inch touchscreen, 800 x 480 | 1 | [Waveshare 4-DSI-TOUCH-A](https://www.amazon.com/waveshare-Capacitive-Display-Compatible-Toughened/dp/B0GXDYTM6L) | **4-DSI-TOUCH-A**, for Pi 5 |
| MG90S servo | 2 | [2-pack](https://www.amazon.com/DiGiYes-Geared-Helicopter-Airplane-Controls/dp/B0FFB591WW) | **180 degrees**, metal gears |
| M2.5 x 4 mm heat-set inserts | 25 | [Kit with an iron tip](https://www.amazon.com/Hwa-Goo-Printing-dimensions-different/dp/B0HGR6XRP6) | **About 4.5 mm wide, for a 4 mm hole.** The common 3.5 mm ones are too loose. Tip must fit your iron |
| M2.5 x 8 mm pan head screws | 35 | [100-pack](https://www.amazon.com/M2-5-0-45-Head-Phillips-Machine-Screw/dp/B071VDGGFN) | **Head 5 mm wide or less** |
| Momentary push button, 7 mm hole | 1 | [12-pack](https://www.amazon.com/PBS-110-Momentary-Button-Switch-Normally/dp/B0DHCL1G9M) | **Normally open** |
| Round power socket, 5.5 x 2.1 mm | 1 | [24-pack](https://www.amazon.com/Sissatthai-Connector-Barrel-Female-Socket/dp/B0G2CQ75DT) | **8 mm hole**, 3 A |

## Electronics

| Part | Need | Example | Check |
|---|---|---|---|
| Raspberry Pi 5, 4 GB | 1 | [Board](https://www.amazon.com/Raspberry-Single-2-4GHz-Quad-core-Cortex-A76/dp/B0CLV7DFD2) | |
| Active Cooler for Pi 5 | 1 | [Cooler](https://www.amazon.com/Official-Active-Cooler-Raspberry-Temperature-Controlled/dp/B0CNW52ZMC) | The flat official style |
| Pi 5 power supply, 27 W USB-C | 1 | [Supply](https://www.amazon.com/iRasptek-USB-C-Supply-Raspberry-5%EF%BC%885-1V/dp/B0CT2HH7FJ) | 5.1 V, 5 A |
| MicroSD card, 32 GB or more | 1 | Any known brand | |
| Raspberry Pi Camera Module 3 | 1 | [Standard](https://www.amazon.com/Raspberry-Pi-Camera-Module/dp/B0BRY6MVXL) | **Standard**, not Wide |
| Pi 5 camera cable, 22 to 15 pin, 30 cm | 1 | [Waveshare](https://www.amazon.com/waveshare-CSI-Cable-Pi5-Camera/dp/B0CX1SFD44) | **300 mm** |
| Microphone and sound board | 1 | [reSpeaker Lite, from Seeed](https://www.seeedstudio.com/ReSpeaker-Lite-p-5928.html) | **USB board without the ESP32.** The Amazon listings contradict themselves |
| Speaker, 8 ohm 2 W, 30 x 20 x 7 mm | 1 | [Waveshare 2030 type B](https://www.amazon.com/waveshare-Speaker-8%CE%A9-2W-Connector/dp/B0D9B7LQHK) | Its small plug may not fit the sound board. If so, solder the wires to one that does |
| Servo board, PCA9685 | 1 | [Board](https://www.amazon.com/PCA9685-Channel-12-bit-Driver-Module/dp/B0CP79MNHT) | |
| Capacitor, 1000 uF 16 V | 1 | [5-pack](https://www.amazon.com/Projects-Radial-Electrolytic-Capacitor-1000uF/dp/B07YN6DS58) | |
| Servo power adapter, 5 V 3 A | 1 | [UL listed](https://www.amazon.com/clp/B09JW38H3X) | **5 V only, center positive, 5.5 x 2.1 mm.** 9 V or 12 V would burn out the servos |

## Cables and small things

| Part | Need | Example or note |
|---|---|---|
| Short USB-A to USB-C data cable | 1 | [Right-angle 3-pack](https://www.amazon.com/HOTNOW-Portable-Charger-Braided-Charging/dp/B0DV4Q7CSM). **Both plugs right-angled, sticking out under 14 mm, and carrying data** |
| Stick-on steel wheel weights, 1/4 oz | 90 | [240-pack](https://www.amazon.com/CK-Auto-Adhesive-EasyPeel-Motorcycles/dp/B06XDG1JJH). **19 mm wide or less.** They keep Clank from tipping |
| Servo extension lead, 15 cm | 1 | Any |
| Jumper wires, 20 cm | 20 | Socket to socket, and pin to socket |
| Foam tape, 1 mm, double-sided | 1 | Any |
| Black cloth tape, 50 mm | 1 | Any |
| PETG, terracotta | 0.35 kg | |
| PETG, near-black | 0.15 kg | |
| Pi 5 display cable, 30 cm | 1 | Only if the screen's own cable is under 25 cm |

## Tools

3D printer (designed for a Bambu P1S, 0.4 mm nozzle), soldering iron and solder, small screwdriver, calipers.

## What to print, and when

1. Now: `print/1-fit-test.3mf`
2. Now: the two arms (terracotta) and two pods (near-black), `print/2-*.3mf`
3. Body: after an insert fits the test block, and you have measured the button and socket
4. Lid, neck and head: after a servo and its horn fit the test block

The [design page](https://claude.ai/artifact/1xGuFbGZ1NXh4Reu8K4VGd) has the other pieces and the steps to build it.
