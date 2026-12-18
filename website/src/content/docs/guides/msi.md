---
title: Windows installers
description: Build .msi installers for Windows.
sidebar:
  order: 3
---

Use the `msi` target to build a Windows Installer package:

```sh
livraison pack --target msi \
  --name my-tool \
  --version 1.2.0 \
  --description "A tool that does useful things." \
  --out ./dist
```

This creates `dist/my-tool.msi`. The version defaults to `0.0.0` when `--version` is omitted.

The installer shows a minimal setup wizard and adds the installation directory to the user's `PATH`.

:::caution
The `pack` command doesn't add `--bin-file` binaries to MSI installers yet. Use the
[PowerShell install script](../install-scripts/) to distribute binaries on Windows in the meantime.
:::

## Keep the product identity stable

Livraison derives the installer's product and component identifiers from `--name`. Keep the name the same across
releases so that Windows treats new versions as upgrades of the same product.
