import { readFileSync } from "fs";
import { WASI } from "wasi";

// Suppress the WASI Warning
process.removeAllListeners("warning").on("warning", (err) => {
  if (err.name !== "ExperimentalWarning" && !err.message.includes("wasi")) {
    // oxlint-disable-next-line no-console
    console.warn(err);
  }
});

const bytes = readFileSync(new URL("./livraison.wasm", import.meta.url));

const cwd = process.cwd();
const wasi = new WASI({
  env: {
    RUST_BACKTRACE: "1",
    COLOR: "1",
    CLICOLOR_FORCE: "1",
  },

  version: "preview1",
  args: ["livraison.js", ...process.argv.slice(2)],
  preopens: {
    "/": cwd,
  },
});

const wasm = await WebAssembly.compile(bytes as any);

const instance = await WebAssembly.instantiate(wasm, wasi.getImportObject() as any);

process.exitCode = wasi.start(instance);
