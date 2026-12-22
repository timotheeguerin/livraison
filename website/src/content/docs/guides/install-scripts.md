---
title: Install scripts
description: Generate shell and PowerShell scripts that install your tool from a download URL.
sidebar:
  order: 4
---

The `script` command generates a standalone install script that detects the user's platform, downloads the matching
archive, and adds your binary to the `PATH`. Publish the script next to your release so users can install your tool
with a single command.

## Generate the scripts

```sh
livraison script --target sh \
  --name MyTool \
  --bin-name my-tool \
  --download-url "https://github.com/me/my-tool/releases/download/{version}/{filename}" \
  --latest-download-url "https://github.com/me/my-tool/releases/latest/download/{filename}" \
  --out install.sh

livraison script --target pwsh \
  --name MyTool \
  --bin-name my-tool \
  --download-url "https://github.com/me/my-tool/releases/download/{version}/{filename}" \
  --latest-download-url "https://github.com/me/my-tool/releases/latest/download/{filename}" \
  --out install.ps1
```

`--bin-name` defaults to `--name`.

## Release archives

The scripts download one archive per platform. By default, the archive is named `{bin_name}-{target}.tar.gz` for the
shell script and `{bin_name}-{target}.zip` for the PowerShell script. Use `--filename` to choose a different name.

| Script     | Platform             | `{target}`      |
| ---------- | -------------------- | --------------- |
| Shell      | macOS, Intel         | `darwin-x64`    |
| Shell      | macOS, Apple silicon | `darwin-arm64`  |
| Shell      | Linux, x64           | `linux-x64`     |
| Shell      | Linux, ARM64         | `linux-arm64`   |
| PowerShell | Windows, x64         | `windows-x64`   |
| PowerShell | Windows, ARM64       | `windows-arm64` |

The shell script falls back to `linux-x64` and the PowerShell script falls back to `windows-x64` on unrecognized
platforms.

## Template variables

`--download-url`, `--latest-download-url`, and `--filename` accept these variables:

| Variable     | Value                                                                    |
| ------------ | ------------------------------------------------------------------------ |
| `{version}`  | Version requested by the user. Not available in `--latest-download-url`. |
| `{target}`   | Platform target from the table above                                     |
| `{bin_name}` | Binary name                                                              |
| `{filename}` | Archive file name. Not available in `--filename`.                        |

When the user doesn't request a version, the script downloads from `--latest-download-url`. If you omit it, the script
uses `--download-url` with `{version}` set to `latest`.

## Run the scripts

### Shell

```sh
curl -fsSL https://github.com/me/my-tool/releases/latest/download/install.sh | bash
```

The script installs the binary to `~/.<bin_name>/bin` and adds that directory to the `PATH` in your shell
configuration file (`.zshrc`, `.bashrc`, or the fish configuration).

| Option               | Description                                   |
| -------------------- | --------------------------------------------- |
| `--version <ver>`    | Install a specific version instead of latest. |
| `-s`, `--skip-shell` | Don't update the shell configuration file.    |

Pass options after `bash -s --`:

```sh
curl -fsSL https://github.com/me/my-tool/releases/latest/download/install.sh | bash -s -- --version 1.2.0
```

### PowerShell

```powershell
irm https://github.com/me/my-tool/releases/latest/download/install.ps1 | iex
```

The script installs the binary to `~\.<bin_name>`, or to the directory in the `<BIN_NAME>_INSTALL` environment
variable, adds it to the user's `PATH`, and registers it in the list of installed programs.

| Parameter                 | Description                                              |
| ------------------------- | -------------------------------------------------------- |
| `-Version <ver>`          | Install a specific version instead of latest.            |
| `-NoPathUpdate`           | Don't add the binary to the user's `PATH`.               |
| `-NoRegisterInstallation` | Don't add the tool to the list of installed programs.    |
| `-DownloadWithoutCurl`    | Download with `Invoke-RestMethod` instead of `curl.exe`. |
