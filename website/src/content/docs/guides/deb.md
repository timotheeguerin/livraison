---
title: Debian packages
description: Build .deb packages for Debian, Ubuntu, and other Debian-based distributions.
sidebar:
  order: 1
---

Use the `deb` target to build a Debian package:

```sh
livraison pack --target deb \
  --arch x64 \
  --name my-tool \
  --version 1.2.0 \
  --description "A tool that does useful things." \
  --bin-file ./target/release/my-tool \
  --data ./resources \
  --out ./dist
```

This creates `dist/my-tool.deb`.

## Package contents

Each file passed with `--bin-file` is installed to `/usr/bin/<file name>` with mode `0755`, regardless of the
input file's permissions. Repeat `--bin-file` to include more than one binary. Use `--bin-name <name>` to set
the installed command name; provide one name for every binary, in the same order.

Files passed with `--data` are installed under `/usr/share/<package name>`. When given a directory, Livraison
includes its files recursively and preserves their paths relative to that directory.

The package metadata comes from the command-line options:

| Control field  | Value                                                                                                 |
| -------------- | ----------------------------------------------------------------------------------------------------- |
| `Package`      | `--name`                                                                                              |
| `Version`      | `<version>-<revision>`, with defaults of `1.0.0` and `1`                                              |
| `Description`  | `--description`, or `No description.`                                                                 |
| `Architecture` | `amd64` for `--arch x64`, `arm64` for `--arch arm64`, or `all` for architecture-independent payloads. |

Use `--arch all` to build one package when its contents are architecture-independent. Use `--arch x64` or
`--arch arm64` for native binaries, and build one package for each architecture you distribute.

If you're repackaging the same upstream version as an older DEB built with Livraison's previous default revision
of `12`, use `--revision 13` or higher so package managers treat it as an upgrade.

## Install the package

```sh
sudo dpkg -i ./dist/my-tool.deb
```

To check the package without installing it, inspect it with `dpkg-deb`:

```sh
dpkg-deb --info ./dist/my-tool.deb
dpkg-deb --contents ./dist/my-tool.deb
```
