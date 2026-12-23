# Livraison agent instructions

## Packaging

- Generate packages in-process in both native and npm/WASI CLIs. Use platform tools only to verify artifacts, never to generate packages.
- Package prebuilt files into native installers. Do not import npm/Python packages or convert existing installers.
- Use shared payload roles (`bin`, `config`, `data`). Each packer resolves native paths and behavior; report unsupported roles.

## Tests and changes

- The default suite (`pnpm test`) must never modify developer or host state. Use unique, test-owned temporary directories for fixtures, outputs, and extraction; clean them up on failure. Isolate subprocess `HOME`, XDG config, and caches when needed.
- Inspect or extract packages instead of installing them. Test npm tarballs offline in a temporary project with its own cache; never install globally.
- Run real install, upgrade, and uninstall tests only in explicit disposable container, VM, or CI jobs. Regular tests must not use elevated privileges or modify host package databases, registries, shell profiles, persistent `PATH`, or services. Cleanup afterward is not isolation.
- Choose the simplest sound design. Reuse code; avoid hypothetical abstractions, options, fallbacks, and checks for states ruled out by types or invariants. Validate inputs at boundaries and report failures clearly.
- Test observable regressions and edge cases; avoid redundant or implementation-detail assertions. Update relevant website docs and examples for user-visible behavior, CLI options, targets, or workflows.
- See the [README build-from-source section](README.md#build-from-source) for setup and validation. Build before npm CLI tests.
