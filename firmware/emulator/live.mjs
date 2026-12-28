import { writeFileSync } from "node:fs";
import { EmulatedBoard } from "./board.mjs";

const TICK = 0.02;
const PRESS_LASTS_MS = 150;
const [program, rom, report] = process.argv.slice(2);
const board = new EmulatedBoard(program, rom);
const began = performance.now();

board.hear = (words) => process.stdout.write(words);
process.stdin.on("data", (bytes) => board.send(bytes));
process.stdin.on("end", () => process.exit());
process.on("SIGUSR1", () => {
  board.press(true);
  setTimeout(() => board.press(false), PRESS_LASTS_MS);
});

setInterval(() => {
  if (board.now < (performance.now() - began) / 1000) board.run(TICK);
  const range = (pulses) => pulses.length && [Math.min, Math.max].map((pick) => Math.round(pick(...pulses.map((p) => p.wide))));
  writeFileSync(report, JSON.stringify({ pan: range(board.pulses.pan), tilt: range(board.pulses.tilt), at: board.now }));
}, 5);
