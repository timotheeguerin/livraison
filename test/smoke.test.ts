import { execFileSync } from "node:child_process";
import { fileURLToPath } from "node:url";
import { expect, it } from "vitest";

it("runs the pack command through the npm CLI", () => {
  const cli = fileURLToPath(new URL("../js/livraison-cli/cmd/cli.js", import.meta.url));

  const output = execFileSync(process.execPath, [cli, "pack", "--help"], { encoding: "utf8" });

  expect(output).toContain("--bin-file");
});
