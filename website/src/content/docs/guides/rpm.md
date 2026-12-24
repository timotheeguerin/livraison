---
title: RPM packages
description: Build .rpm packages for Fedora, RHEL, openSUSE, and other RPM-based distributions.
sidebar:
  order: 2
---

Use the `rpm` target to build an RPM package:

```sh
livraison pack --target rpm \
  --arch x64 \
  --name my-tool \
  --version 1.2.0 \
  --license MIT \
  --description "A tool that does useful things." \
  --bin-file ./target/release/my-tool \
  --data ./resources \
  --out ./dist
```

This creates `dist/my-tool.rpm`.

## Package contents

Each file passed with `--bin-file` is installed to `/usr/bin/<file name>` with mode `0755`. Repeat
`--bin-file` to include more than one binary. Use `--bin-name <name>` to set the installed command name; provide
one name for every binary, in the same order.

Files passed with `--data` are installed under `/usr/share/<package name>`. When given a directory, Livraison
includes its files recursively and preserves their paths relative to that directory.

The package metadata comes from the command-line options:

| Tag           | Value                                                                                                       |
| ------------- | ----------------------------------------------------------------------------------------------------------- |
| `Name`        | `--name`                                                                                                    |
| `Version`     | `--version`, or `1.0.0` when omitted                                                                        |
| `Release`     | `--revision`, or `1` when omitted                                                                           |
| `Summary`     | First line of the description                                                                               |
| `Description` | `--description`, or `No description.`                                                                       |
| `Arch`        | `x86_64` for `--arch x64`, `aarch64` for `--arch arm64`, or `noarch` for architecture-independent payloads. |
| `License`     | `--license`, or `Unknown` when omitted                                                                      |

Use `--arch all` to build one `noarch` package when its contents are architecture-independent. Use `--arch x64` or
`--arch arm64` for native binaries, and build one package for each architecture you distribute.

## Install the package

```sh
sudo rpm -i ./dist/my-tool.rpm
```

To check the package without installing it, query it with `rpm`:

```sh
rpm -qip ./dist/my-tool.rpm
rpm -qlp ./dist/my-tool.rpm
```
