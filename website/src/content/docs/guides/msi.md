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
  --publisher "Example Inc." \
  --bin-file ./my-tool.exe \
  --data ./resources \
  --out ./dist
```

This creates `dist/my-tool.msi` for Windows x64, with `Example Inc.` as the publisher and
`my-tool.exe` as the executable. Repeat `--bin-file` to include additional files.

The installer shows a minimal setup wizard, installs for the current user, and adds the
installation directory to the user's `PATH`. Restart any running terminals and applications
that need to pick up the new `PATH`.

Use `--bin-name <name>` to choose the installed command name; provide one name for every `--bin-file`, in the
same order. Files passed with `--data` are installed under the application's `data` directory. When given a
directory, Livraison includes its files recursively and preserves their paths relative to that directory.

## Keep the product identity stable

Keep `--name` the same across releases so Windows replaces the older version instead of
installing a separate product. Downgrades are blocked; uninstall the newer version first if
you need to go back.

Use a numeric `major.minor.build` version, up to `255.255.65535`. The version defaults to
`0.0.0` when omitted. Increase one of the three fields for each upgrade.
