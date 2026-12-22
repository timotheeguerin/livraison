---
title: RPM packages
description: Build .rpm packages for Fedora, RHEL, openSUSE, and other RPM-based distributions.
sidebar:
  order: 2
---

Use the `rpm` target to build an RPM package:

```sh
livraison pack --target rpm \
  --name my-tool \
  --version 1.2.0 \
  --description "A tool that does useful things." \
  --bin-file ./target/release/my-tool \
  --out ./dist
```

This creates `dist/my-tool.rpm`.

## Package contents

Each file passed with `--bin-file` is installed to `/usr/local/bin/<file name>` and marked as executable. Repeat
`--bin-file` to include more than one binary.

The package metadata comes from the command-line options:

| Tag           | Value                                 |
| ------------- | ------------------------------------- |
| `Name`        | `--name`                              |
| `Version`     | `--version`, or `1.0.0` when omitted  |
| `Release`     | `1`                                   |
| `Summary`     | First line of the description         |
| `Description` | `--description`, or `No description.` |
| `Arch`        | `noarch`                              |

## Install the package

```sh
sudo rpm -i ./dist/my-tool.rpm
```

To check the package without installing it, query it with `rpm`:

```sh
rpm -qip ./dist/my-tool.rpm
rpm -qlp ./dist/my-tool.rpm
```
