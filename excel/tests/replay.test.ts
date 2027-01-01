import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import * as wrapper from "../../wasm/js/index.js";
import { setEngine } from "../src/engine.ts";
import * as functions from "../src/functions.ts";
import { bitsOf, readFixtures, type FixtureRow } from "./lib/fixtures.ts";

const MODES = ["half_even", "half_up", "half_down", "up", "down", "ceiling", "floor"];
const READINGS = ["exact", "shortest"];

/** Wrapper `f64` member to the custom function that binds it. */
const BOUND: Record<string, string> = {
  roundDecimals: "decimals",
  roundSignificant: "figures",
  roundToMultiple: "multiple",
  divideRounded: "divideRounded",
  writeFixed: "formatFixed",
  writeScientific: "formatScientific",
};

/** Fixture function to the wrapper member. */
const MEMBER: Record<string, string> = {
  round_decimals: "roundDecimals",
  round_significant: "roundSignificant",
  round_to_multiple: "roundToMultiple",
  divide_rounded: "divideRounded",
  format_fixed: "writeFixed",
  format_scientific: "writeScientific",
};

function code(table: readonly string[], name: string | undefined): number {
  const i = table.indexOf(name ?? "");
  assert.ok(i >= 0, `unknown name ${String(name)}`);
  return i;
}

type Fn = (...a: never[]) => unknown;
const custom = functions as unknown as Record<string, Fn>;
const wrap = wrapper as unknown as Record<string, Fn>;

/** Call a function with the fixture arguments, as the custom function and as the wrapper. */
function both(row: FixtureRow, member: string, bound: string): [() => unknown, () => unknown] {
  const a = row.args;
  const run = (f: Fn | undefined, coded: boolean): unknown => {
    assert.ok(f, `missing function for ${member}`);
    const pick = (t: readonly string[], n: string | undefined): unknown =>
      coded ? code(t, n) : String(n).replaceAll(/_(\w)/g, (_, c: string) => c.toUpperCase());
    const g = f as (...v: unknown[]) => unknown;
    switch (member) {
      case "roundDecimals":
      case "roundSignificant":
      case "roundToMultiple":
        return g(Number(a[1]), Number(a[2]), pick(MODES, a[3]), pick(READINGS, a[4]));
      case "divideRounded":
        return g(Number(a[0]), Number(a[1]), pick(MODES, a[2]));
      default:
        return g(Number(a[0]), Number(a[1]), pick(MODES, a[2]), pick(READINGS, a[3]));
    }
  };
  return [(): unknown => run(custom[bound], true), (): unknown => run(wrap[member], false)];
}

function same(got: unknown, want: unknown, label: string): void {
  if (typeof want === "number") {
    assert.equal(typeof got, "number", label);
    assert.equal(bitsOf(got as number), bitsOf(want), label);
  } else if (typeof want === "bigint") {
    assert.equal(got, want.toString(), label);
  } else {
    assert.equal(got, want, label);
  }
}

await test("every f64 member of the wrapper has a custom function", (): void => {
  const members = Object.keys(wrapper).filter(
    (k) =>
      // Excel cells carry double values; ratio objects and bigint inputs need a separate cell API.
      typeof wrap[k] === "function" &&
      !/(F32|Ratio|I64)$/.test(k) &&
      k !== "init" &&
      k !== "RoundingError",
  );
  assert.ok(members.length > 0);
  for (const member of members) {
    const bound = BOUND[member];
    assert.ok(bound !== undefined, `no custom function for wrapper member ${member}`);
    assert.equal(typeof custom[bound], "function", `no custom function for member ${member}`);
  }
});

await test("replay of every fixture row of a bound function", async (): Promise<void> => {
  const wasm = process.env.RICEMATH_ROUNDING_WASM;
  assert.ok(wasm, "RICEMATH_ROUNDING_WASM must be set");
  await wrapper.init(await readFile(wasm));
  setEngine({ f64: wrapper });
  const rows = await readFixtures(
    new URL("../../tests/fixtures/values.tsv", import.meta.url).pathname,
  );
  let replayed = 0;
  let unsafeSkipped = 0;
  const skipped = new Map<string, number>();
  for (const row of rows) {
    if (row.args[0] === "f32") continue;
    // A custom function takes a number: an integer above 2^53 - 1 is #NUM!, so it cannot replay.
    if (
      row.fn === "divide_rounded" &&
      row.error === "" &&
      row.args.slice(0, 2).some((v) => !Number.isSafeInteger(Number(v)))
    ) {
      unsafeSkipped += 1;
      continue;
    }
    const member = MEMBER[row.fn];
    const bound = member === undefined ? undefined : BOUND[member];
    if (member === undefined || bound === undefined) {
      skipped.set(row.fn, (skipped.get(row.fn) ?? 0) + 1);
      continue;
    }
    const [viaCustom, viaWrapper] = both(row, member, bound);
    const label = `${row.fn} ${row.args.join(";")}`;
    if (row.error !== "") {
      assert.throws(viaCustom, /^Error: #(NUM|VALUE)!/, label);
      assert.throws(viaWrapper, /./, label);
    } else {
      const want =
        member === "divideRounded"
          ? BigInt(row.value)
          : member.startsWith("write")
            ? row.value
            : Number(row.value);
      const got = viaCustom();
      same(got, want, label);
      same(
        got,
        typeof want === "bigint" ? (viaWrapper() as bigint).toString() : viaWrapper(),
        label,
      );
    }
    replayed += 1;
  }
  console.log(
    `replayed ${String(replayed)} rows; unsafe-integer skipped ${String(unsafeSkipped)}; not bound: ${JSON.stringify([...skipped])}`,
  );
  assert.ok(replayed > 12000, `only ${String(replayed)} rows replayed`);
});
