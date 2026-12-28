import assert from "node:assert/strict";
import { EmulatedBoard } from "./board.mjs";

const board = new EmulatedBoard(process.argv[2], process.argv[3]);
const last = (name) => board.pulses[name].at(-1);
const near = (pulse, wide, what) => assert(Math.abs(pulse.wide - wide) < 3, `${what}: ${pulse.wide.toFixed(1)} instead of ${wide}`);
const keep = (order, seconds) => {
  for (let spent = 0; spent < seconds; spent += 0.1) {
    board.send(order);
    board.run(0.1);
  }
};

board.run(0.6);
assert(board.connected, "the computer never saw the board");
assert.equal(board.pulses.pan.length + board.pulses.tilt.length, 0, "motors moved before any order");
console.log("ok  motors stay limp until the first order");

keep("aim 0 0 0 0 0 0\n", 0.3);
near(last("pan"), 1500, "middle");
near(last("tilt"), 1500, "middle");
const apart = board.pulses.pan.slice(-2);
assert(Math.abs(apart[1].at - apart[0].at - 0.02) < 1e-4, "pulses are not 20 ms apart");
console.log("ok  the middle is 1500 microseconds, 50 times a second");

let from = board.pulses.pan.length;
keep("aim 9999 9999 0 0 0 0\n", 1.6);
near(last("pan"), 1500 + (60 * 2000) / 180, "right limit");
near(last("tilt"), 1500 + (15 * 2000) / 180, "up limit");
const steps = board.pulses.pan.slice(from).map((pulse, index, all) => (index ? pulse.wide - all[index - 1].wide : 0));
assert(Math.max(...steps) < 24, `a jump of ${Math.max(...steps)} microseconds`);
keep("aim -9999 -9999 0 0 0 0\n", 2.4);
near(last("pan"), 1500 - (60 * 2000) / 180, "left limit");
near(last("tilt"), 1500 - (8 * 2000) / 180, "down limit");
console.log("ok  wild orders stop at 60 degrees each way, 15 up and 8 down, without a jump");

board.send("aim 600 0 0 0 0 0\n");
board.run(1.0);
const stopped = last("pan");
board.run(2.0);
near(last("pan"), stopped.wide, "still after the connection was lost");
assert(stopped.wide < 1500 + (60 * 2000) / 180 - 50, "it kept going without a connection");
board.run(3.0);
assert(board.now - last("pan").at > 0.5, "the motors never rested");
console.log("ok  a lost connection stops the head, then rests the motors");

board.heard = "";
board.press(true);
board.run(0.1);
assert.equal(board.heard, "tap\n");
board.run(1.4);
board.press(false);
board.run(0.1);
assert.equal(board.heard, "tap\nhold\n");
console.log("ok  the button says tap, then hold");

board.send("rubbish\naim 1 2\n");
keep("aim 100 0 0 0 0 0\n", 2.5);
near(last("pan"), 1500 + (10 * 2000) / 180, "after rubbish");
assert.equal(board.resets, 0, "the board restarted by itself");
console.log("ok  rubbish is ignored and nothing restarted");
