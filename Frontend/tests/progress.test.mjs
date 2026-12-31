import test from "node:test";
import assert from "node:assert/strict";
import { duration, smoothRate, summarize } from "../src/progress.ts";

const source = { done: 25, size: 0, estimate: 100, rate: 5 };

test("real size supersedes a forecast, including on resume", () => {
  const before = summarize([source]);
  assert.equal(before.percent, 25);
  assert.equal(before.seconds, 15);
  const exact = summarize([{ ...source, size: 50 }]);
  assert.equal(exact.estimated, false);
  assert.equal(exact.remaining, 25);
  assert.equal(exact.percent, 50);
  assert.equal(exact.seconds, 5);
});

test("missing or exhausted forecast cannot claim completion", () => {
  for (const estimate of [undefined, 20, 25]) {
    const result = summarize([{ ...source, estimate }]);
    assert.equal(result.percent, null);
    assert.equal(result.seconds, null);
  }
  assert.equal(summarize([{ ...source, size: 25 }]).percent, 100);
  assert.equal(summarize([{ ...source, done: 99999, size: 100000 }]).percent, 99.9);
});

test("combined progress uses bytes and aggregate speed, never averages percentages", () => {
  const result = summarize([source, { done: 75, size: 300, rate: 10 }, { done: 100, size: 100, rate: 0 }]);
  assert.equal(result.percent, 40);
  assert.equal(result.rate, 15);
  assert.equal(result.seconds, 20);
  assert.equal(result.estimated, true);
  assert.equal(duration(3661), "01:01:01");
});

test("stalled or paused data does not keep an old ETA", () => {
  assert.equal(summarize([{ ...source, rate: 0 }]).seconds, null);
  const previous = { ...source, at: 1000 };
  const next = { ...source, rate: 15 };
  assert.equal(smoothRate(previous, next, 5000), 15);
  assert.equal(smoothRate(previous, { ...next, done: 0 }, 1300), 15);
  const rate = smoothRate(previous, next, 1400);
  assert.ok(rate > 5 && rate < 15);
});
