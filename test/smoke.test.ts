import { execFileSync, spawnSync } from "node:child_process";
import { fileURLToPath } from "node:url";
import { expect, it } from "vitest";

const cli = fileURLToPath(new URL("../js/livraison-cli/cmd/cli.js", import.meta.url));

it("runs the pack command through the npm CLI", () => {
  const output = execFileSync(process.execPath, [cli, "pack", "--help"], { encoding: "utf8" });

  expect(output).toContain("--bin-file");
});

it("fails when packaging a DEB without an architecture", () => {
  const result = spawnSync(process.execPath, [cli, "pack", "--target", "deb", "--name", "test"], {
    encoding: "utf8",
  });

  expect(result.status).toBe(2);
  expect(result.stderr).toContain("--arch <ARCH>");
});
