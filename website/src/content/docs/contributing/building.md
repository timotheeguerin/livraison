---
title: Build from source
description: Set up a development environment and build Livraison.
---

Livraison is written in Rust. The npm package wraps a WebAssembly build of the same CLI.

## Set up your environment

Install or update [mise](https://mise.jdx.dev/installing-mise.html) and
[activate it in your shell](https://mise.jdx.dev/shell-setup.html). Mise installs Node.js from `mise.toml`, pnpm from
`package.json`, and Rust and its targets from `rust-toolchain.toml`. On Linux, install `dpkg`, `lintian`, and `rpm` to
run the package integration tests.

```sh
mise trust
mise install
pnpm install --frozen-lockfile
```

## Build and test

```sh
pnpm build
pnpm test
pnpm lint
pnpm format:check
```

The build produces the native CLI in `target/debug` and the npm CLI in `js/livraison-cli/dist`.

## Work on the docs

The documentation site lives in `website/` and uses [Starlight](https://starlight.astro.build/). Start a local server
with live reload:

```sh
pnpm --filter @livraison/website dev
```
