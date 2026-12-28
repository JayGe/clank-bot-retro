import { readFileSync } from "node:fs";
import { ConsoleLogger, GPIOPinState, LogLevel, Simulator, USBCDC } from "rp2040js";

const FLASH = 0x10000000;
const PINS = { pan: 7, tilt: 8 };
const BUTTON = 9;
const ORDERS_ARRIVE_ON = 1;

function flash(chip, path) {
  const file = readFileSync(path);
  for (let at = 0; at < file.length; at += 512) {
    if (file.readUInt32LE(at) !== 0x0a324655) throw new Error("this is not a file for the motor board");
    chip.flash.set(file.subarray(at + 32, at + 32 + file.readUInt32LE(at + 16)), file.readUInt32LE(at + 12) - FLASH);
  }
}

function bootrom(path) {
  const words = readFileSync(path, "utf8").match(/0x[0-9a-f]+/gi).map(Number);
  if (words.length !== 4096) throw new Error(`the boot program has ${words.length} words, not 4096`);
  return new Uint32Array(words);
}

export class EmulatedBoard {
  constructor(program, rom) {
    this.simulator = new Simulator();
    this.chip = this.simulator.rp2040;
    this.chip.logger = new ConsoleLogger(LogLevel.Error);
    this.chip.loadBootrom(bootrom(rom));
    flash(this.chip, program);
    this.pulses = { pan: [], tilt: [] };
    this.heard = "";
    this.connected = false;
    this.resets = 0;
    this.chip.peripherals[0x40058].onWatchdogTrigger = () => this.resets++;
    for (const [name, pin] of Object.entries(PINS)) this.watch(name, this.chip.gpio[pin]);
    this.press(false);
    this.usb = new USBCDC(this.chip.usbCtrl);
    this.usb.outEndpoint = ORDERS_ARRIVE_ON;
    this.usb.onDeviceConnected = () => (this.connected = true);
    this.usb.onSerialData = (bytes) => this.hear(Buffer.from(bytes).toString());
    this.chip.core.PC = FLASH;
  }

  get now() {
    return this.simulator.clock.nanos / 1e9;
  }

  hear(words) {
    this.heard += words;
  }

  watch(name, pin) {
    let rose = 0;
    pin.addListener((state) => {
      if (state === GPIOPinState.High) rose = this.now;
      else if (rose) this.pulses[name].push({ at: rose, wide: (this.now - rose) * 1e6 });
    });
  }

  press(down) {
    this.chip.gpio[BUTTON].setInputValue(!down);
  }

  send(words) {
    for (const byte of Buffer.from(words)) this.usb.sendSerialByte(byte);
  }

  run(seconds) {
    const { chip, simulator } = this;
    const end = this.now + seconds;
    while (this.now < end) {
      if (chip.core.waiting) simulator.clock.tick(simulator.clock.nanosToNextAlarm);
      else simulator.clock.tick(chip.core.executeInstruction() * 8);
    }
  }
}
