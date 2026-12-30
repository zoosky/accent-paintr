// Runs a program for `wasm32-wasip1` with Node.js:
//
//   export CARGO_TARGET_WASM32_WASIP1_RUNNER="node --no-warnings $PWD/accent-paintr-core/tests/wasi.mjs"
//   cargo test -p accent-paintr-core --target wasm32-wasip1
//
// Like a plugin, it has no access to files and no threads.
import { readFile } from "node:fs/promises";
import { WASI } from "node:wasi";

const [program, ...args] = process.argv.slice(2);
const wasi = new WASI({ version: "preview1", args: [program, ...args], env: {}, preopens: {} });
const module = await WebAssembly.compile(await readFile(program));
const instance = await WebAssembly.instantiate(module, wasi.getImportObject());
process.exit(wasi.start(instance));
