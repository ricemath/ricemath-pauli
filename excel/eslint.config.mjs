import { createRequire } from "node:module";
import { homedir } from "node:os";
import { resolve } from "node:path";
import { fileURLToPath } from "node:url";

const require = createRequire(
  resolve(
    process.env.RICEMATH_JS_TOOLS ?? resolve(homedir(), ".local/share/ricemath-js-tools"),
    "package.json",
  ),
);
const tseslint = require("typescript-eslint");
const typescript = require("typescript");
const root = fileURLToPath(new URL(".", import.meta.url));
const options = typescript.readConfigFile(resolve(root, "tsconfig.json"), typescript.sys.readFile);
const parsed = typescript.parseJsonConfigFileContent(options.config, typescript.sys, root);
const program = typescript.createProgram({
  rootNames: [
    ...parsed.fileNames,
    ...typescript.sys.readDirectory(resolve(root, "tests"), [".ts"]),
  ],
  options: {
    ...parsed.options,
    types: ["node"],
    typeRoots: [resolve(require.resolve("@types/node/package.json"), "../..")],
  },
});

export default tseslint.config({
  files: ["excel/src/**/*.ts", "excel/tests/**/*.ts"],
  extends: [...tseslint.configs.strictTypeChecked, ...tseslint.configs.stylisticTypeChecked],
  languageOptions: { parserOptions: { programs: [program], tsconfigRootDir: root } },
  rules: {
    "no-warning-comments": "error",
    "@typescript-eslint/explicit-function-return-type": "error",
    "max-lines-per-function": ["error", 80],
    complexity: ["error", 20],
  },
});
