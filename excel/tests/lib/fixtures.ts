import { readFile } from "node:fs/promises";

/** One row of `tests/fixtures/values.tsv`. */
export interface FixtureRow {
  readonly fn: string;
  readonly args: readonly string[];
  readonly error: string;
  readonly value: string;
}

/** Read the fixture rows: `#` lines and the header are skipped, fields are tab separated. */
export async function readFixtures(path: string): Promise<FixtureRow[]> {
  const text = await readFile(path, "utf8");
  const rows: FixtureRow[] = [];
  for (const line of text.split("\n")) {
    if (line === "" || line.startsWith("#") || line.startsWith("function\t")) continue;
    const c = line.split("\t");
    rows.push({
      fn: c[0] ?? "",
      args: (c[1] ?? "").split(";"),
      error: c[2] ?? "",
      value: c[3] ?? "",
    });
  }
  return rows;
}

/** The bits of a double, as a 16 digit hex text (a `DataView` read). */
export function bitsOf(x: number): string {
  const view = new DataView(new ArrayBuffer(8));
  view.setFloat64(0, x);
  return view.getBigUint64(0).toString(16).padStart(16, "0");
}
