import { readFileSync } from "node:fs";

const root = new URL("../", import.meta.url);

function readCargoVersion(): string | undefined {
  const cargoToml = readFileSync(new URL("Cargo.toml", root), "utf8");
  const section = cargoToml.split(/^\[workspace\.package\]$/m)[1]?.split(/^\[/m)[0];
  return section?.match(/^version\s*=\s*"([^"]+)"/m)?.[1];
}

function readNpmVersion(): string | undefined {
  const packageJson = JSON.parse(readFileSync(new URL("js/livraison-cli/package.json", root), "utf8"));
  return packageJson.version;
}

const cargoVersion = readCargoVersion();
const npmVersion = readNpmVersion();

if (!cargoVersion || cargoVersion !== npmVersion) {
  process.stderr.write(
    `Cargo workspace version (${cargoVersion}) must match the livraison npm package version (${npmVersion}).\n`,
  );
  process.exit(1);
}

process.stdout.write(`Versions match: ${cargoVersion}\n`);
