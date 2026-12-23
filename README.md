# livraison

Livraison builds installers for command-line binaries. It supports Windows MSI,
macOS PKG, Debian DEB, and RPM packages, and can generate standalone shell and
PowerShell installers.

Read the documentation at https://timotheeguerin.github.io/livraison/.

## Use the CLI

Download a native binary from [GitHub Releases](https://github.com/timotheeguerin/livraison/releases)
or install the WebAssembly CLI with Node.js 20 or newer:

```sh
npm install -g livraison
livraison --help
```

For example, package an existing binary as a Debian installer:

```sh
livraison pack --target deb --arch x64 --name my-tool --bin-file ./my-tool --out ./dist
```

Use `--arch all` for architecture-independent payloads.

## Build from source

Install or update [mise](https://mise.jdx.dev/installing-mise.html) and
[activate it in your shell](https://mise.jdx.dev/shell-setup.html). Mise installs
Node.js 26 from `mise.toml`, pnpm from `package.json`, and Rust and its targets
from `rust-toolchain.toml`. On Linux, install `dpkg`, `lintian`, and `rpm` to run
the package integration tests.

```sh
mise trust
mise install
pnpm install --frozen-lockfile
pnpm build
pnpm test
pnpm lint
pnpm format:check
```

The build produces the native CLI in `target/debug` and the npm CLI in
`js/livraison-cli/dist`. Build before running the npm CLI smoke test.
