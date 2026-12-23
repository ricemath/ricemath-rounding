import { createRequire } from "node:module";
import { homedir } from "node:os";
import { join } from "node:path";

const prefix = process.env.RICEMATH_JS_TOOLS ?? join(homedir(), ".local/share/ricemath-js-tools");
const require = createRequire(join(prefix, "package.json"));
const tseslint = require("typescript-eslint");
const ts = require("typescript");

// One program holds src and tests; Node types come from the tool prefix, not from tsconfig.json.
const program = ts.createProgram({
  rootNames: [
    ...ts.sys.readDirectory(join(import.meta.dirname, "src"), [".ts"]),
    ...ts.sys.readDirectory(join(import.meta.dirname, "tests"), [".ts"]),
  ],
  options: {
    target: ts.ScriptTarget.ES2022,
    module: ts.ModuleKind.NodeNext,
    moduleResolution: ts.ModuleResolutionKind.NodeNext,
    strict: true,
    noEmit: true,
    skipLibCheck: true,
    allowImportingTsExtensions: true,
    noUncheckedIndexedAccess: true,
    types: ["node"],
    typeRoots: [join(prefix, "node_modules/@types")],
  },
});

export default tseslint.config(
  ...tseslint.configs.strictTypeChecked,
  ...tseslint.configs.stylisticTypeChecked,
  {
    files: ["**/*.ts"],
    languageOptions: {
      parserOptions: { programs: [program] },
    },
    rules: {
      "no-warning-comments": "error",
      "@typescript-eslint/explicit-function-return-type": "error",
      "max-lines-per-function": ["error", 80],
      complexity: ["error", 20],
    },
  },
);
