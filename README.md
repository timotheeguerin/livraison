# livraison

Livraison builds installers for command-line binaries. It supports Windows MSI,
Debian DEB, and RPM packages, and can generate standalone shell and PowerShell
installers.

## Use the CLI

Download a native binary from [GitHub Releases](https://github.com/timotheeguerin/livraison/releases)
or install the WebAssembly CLI with Node.js 20 or newer:

```sh
npm install -g livraison
livraison --help
```

For example, package an existing binary as a Debian installer:

```sh
livraison pack --target deb --name my-tool --bin-file ./my-tool --out ./dist
```

## Build from source

Use Node.js 24 or newer, the pnpm version pinned in `package.json`, and
[rustup](https://rustup.rs/) to install the Rust version and targets pinned in
`rust-toolchain.toml`. On Linux, install `dpkg`, `lintian`, and `rpm` to run
the package integration tests.

```sh
rustup toolchain install
pnpm install --frozen-lockfile
pnpm build
pnpm test
pnpm lint
pnpm format:check
```

The build produces the native CLI in `target/debug` and the npm CLI in
`js/livraison-cli/dist`. Build before running the npm CLI smoke test.
