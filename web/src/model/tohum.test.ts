import { test } from "node:test";
import assert from "node:assert/strict";
import { yeniTohum, tohumDenetle } from "./tohum.ts";

test("yeniTohum 64 bit sınırında", () => {
  assert.equal(
    yeniTohum((d) => d.fill(0xffffffff)),
    "18446744073709551615",
  );
  assert.equal(
    yeniTohum((d) => d.fill(0)),
    "0",
  );
  assert.equal(
    yeniTohum((d) => {
      d[0] = 1;
      d[1] = 2;
    }),
    String((1n << 32n) | 2n),
  );
});

test("yeniTohum varsayılan kaynak geçerli tohum üretir", () => {
  assert.ok(tohumDenetle(yeniTohum()));
});

test("tohumDenetle", () => {
  for (const g of ["0", "1", "42", "18446744073709551615"])
    assert.equal(tohumDenetle(g), true, g);
  for (const g of [
    "",
    "012",
    "00",
    "18446744073709551616",
    "-1",
    "+1",
    " 1",
    "1 ",
    "1.5",
    "a",
    "١٢",
  ])
    assert.equal(tohumDenetle(g), false, g);
});
