---
title: CLI reference
description: Commands and options of the Livraison CLI.
---

```sh
livraison [--debug] <command> [options]
```

| Option            | Description            |
| ----------------- | ---------------------- |
| `--debug`         | Enable debug mode.     |
| `-h`, `--help`    | Print help.            |
| `-V`, `--version` | Print the CLI version. |

## `pack`

Create a package for a target platform.

```sh
livraison pack --target <target> --name <name> [options]
```

| Option                    | Description                                                                                                 |
| ------------------------- | ----------------------------------------------------------------------------------------------------------- |
| `-t`, `--target <target>` | **Required.** Package format: `deb`, `rpm`, or `msi`.                                                       |
| `-n`, `--name <name>`     | **Required.** Package name. Also used as the output file name.                                              |
| `--version <version>`     | Product version.                                                                                            |
| `--description <text>`    | Product description.                                                                                        |
| `--publisher <name>`      | Product publisher (MSI only).                                                                               |
| `--arch <arch>`           | **Required for DEB and RPM.** Architecture: `x64`, `arm64`, or `all` for architecture-independent contents. |
| `--revision <revision>`   | Debian revision or RPM release. Defaults to `1`. Use ASCII letters, digits, `.`, `+`, or `~`.               |
| `--license <license>`     | RPM package license (for example, `MIT`). Defaults to `Unknown`.                                            |
| `--bin-file <path>`       | Binary to include in the package. Repeat to include more than one binary.                                   |
| `--bin-name <name>`       | Installed name for each `--bin-file`, in the same order. If used, provide one name per binary.              |
| `--data <path>`           | Data file or directory to include. Directories are included recursively with their relative layout.         |
| `-o`, `--out <dir>`       | Output directory. Defaults to `./dist`.                                                                     |

The package is written to `<out>/<name>.<target>`.

## `script`

Create an installer script that downloads and installs a binary.

```sh
livraison script --target <target> --name <name> --download-url <url> --out <file> [options]
```

| Option                               | Description                                                                |
| ------------------------------------ | -------------------------------------------------------------------------- |
| `-t`, `--target <target>`            | **Required.** Script type: `sh` (or `shell`), or `pwsh` (or `powershell`). |
| `-n`, `--name <name>`                | **Required.** Product name.                                                |
| `--download-url <url>`               | **Required.** URL template to download a specific version.                 |
| `-o`, `--out <file>`                 | **Required.** Path of the generated script.                                |
| `--bin-name <name>`                  | Binary name. Defaults to `--name`.                                         |
| `--filename <template>`              | Archive file name template.                                                |
| `--latest-download-url <url>`        | URL template to download the latest version.                               |
| `--resolve-latest-version-url <url>` | URL that returns the latest version number.                                |

See [Install scripts](../../guides/install-scripts/) for the template variables and the generated scripts' options.
