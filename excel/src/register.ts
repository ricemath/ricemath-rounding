import * as wrapper from "../../wasm/js/index.js";
import { setEngine, setErrorFactory, type ExcelErrorCode } from "./engine.ts";
import * as functions from "./functions.ts";

// The few Office.js names that this page uses; there is no typings package.
declare const Office: { onReady(callback?: () => void): Promise<unknown> };
declare const CustomFunctions: {
  associate(id: string, fn: (...args: never[]) => unknown): void;
  Error: new (code: string, message?: string) => Error;
};
declare const ErrorCode: Record<"invalidNumber" | "notAvailable" | "invalidValue", string>;

/** The wasm module next to this page. */
const WASM_FILE = "./ricemath_rounding_wasm.wasm";

/** Every function id of `functions.json` and the function it names. */
export const ASSOCIATIONS: Record<string, (...args: never[]) => unknown> = {
  DECIMALS: functions.decimals,
  FIGURES: functions.figures,
  FORMAT_FIXED: functions.formatFixed,
  FORMAT_SCIENTIFIC: functions.formatScientific,
  MULTIPLE: functions.multiple,
  DIVIDE_ROUNDED: functions.divideRounded,
};

const CODES: Record<ExcelErrorCode, "invalidNumber" | "notAvailable" | "invalidValue"> = {
  "#NUM!": "invalidNumber",
  "#N/A": "notAvailable",
  "#VALUE!": "invalidValue",
};

async function start(): Promise<void> {
  await Office.onReady();
  const response = await fetch(new URL(WASM_FILE, import.meta.url));
  await wrapper.init(response);
  setEngine({ f64: wrapper });
  setErrorFactory((code, message) => new CustomFunctions.Error(ErrorCode[CODES[code]], message));
  for (const [id, fn] of Object.entries(ASSOCIATIONS)) CustomFunctions.associate(id, fn);
}

void start();
