import { strict as assert } from "node:assert";
import { execFileSync } from "node:child_process";
import { copyFileSync, existsSync, mkdirSync, mkdtempSync, readFileSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { fileURLToPath } from "node:url";
import { expect, it } from "vitest";

const repoRoot = fileURLToPath(new URL("../", import.meta.url));
const packageDir = join(repoRoot, "js/livraison-cli");
const npm = process.platform === "win32" ? "npm.cmd" : "npm";

function runNpm(args: string[], cwd: string): string {
  return execFileSync(npm, args, {
    cwd,
    encoding: "utf8",
    shell: process.platform === "win32",
    timeout: 60_000,
  });
}

it("installs the npm package and builds a Debian package", () => {
  const tempDir = mkdtempSync(join(tmpdir(), "livraison-npm-package-"));

  try {
    const packed = JSON.parse(runNpm(["pack", "--json", "--pack-destination", tempDir], packageDir)) as {
      filename: string;
    }[];
    const tarball = join(tempDir, packed[0].filename);
    const installDir = join(tempDir, "install");
    mkdirSync(installDir);

    runNpm(
      ["install", "--prefix", installDir, "--offline", "--ignore-scripts", "--no-audit", "--no-fund", tarball],
      repoRoot,
    );

    const version = runNpm(["exec", "--offline", "--", "livraison", "--version"], installDir);
    expect(version.trim()).toMatch(/^livraison \d+\.\d+\.\d+$/);

    const fixture = "test-exe";
    const outputDir = "dist";
    copyFileSync(join(repoRoot, "test/fixtures/deb/test-exe"), join(installDir, fixture));

    runNpm(
      [
        "exec",
        "--offline",
        "--",
        "livraison",
        "pack",
        "--target",
        "deb",
        "--name",
        "npm-package-smoke",
        "--bin-file",
        fixture,
        "--out",
        outputDir,
      ],
      installDir,
    );

    const deb = join(installDir, outputDir, "npm-package-smoke.deb");
    expect(existsSync(deb)).toBe(true);
    expect(readFileSync(deb).subarray(0, 8).toString("ascii")).toBe("!<arch>\n");

    if (process.platform === "linux") {
      assert.equal(execFileSync("dpkg-deb", ["-f", deb, "Package"], { encoding: "utf8" }).trim(), "npm-package-smoke");

      const extractedDir = join(installDir, "extracted");
      execFileSync("dpkg-deb", ["-x", deb, extractedDir]);
      assert.equal(
        readFileSync(join(extractedDir, "usr/local/bin/test-exe"), "utf8"),
        readFileSync(join(installDir, fixture), "utf8"),
      );
    }
  } finally {
    rmSync(tempDir, { recursive: true, force: true });
  }
}, 120_000);
