import { test } from "node:test";
import assert from "node:assert/strict";
import { next } from "../src/retry.ts";

const now = new Date("2026-03-02T10:00:00Z");

test("a 2xx ends the delivery", () => {
  assert.deepEqual(next(204, 0, now), { kind: "done" });
});

test("a 404 is retried on the backoff like a 500", () => {
  assert.deepEqual(next(404, 1, now), { kind: "retry", at: new Date("2026-03-02T10:05:00Z") });
  assert.deepEqual(next(500, 1, now), { kind: "retry", at: new Date("2026-03-02T10:05:00Z") });
});

test("a 410 disables the endpoint at once", () => {
  assert.deepEqual(next(410, 0, now), { kind: "disable" });
});
