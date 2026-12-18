FROM mcr.microsoft.com/devcontainers/base:trixie

COPY --from=ghcr.io/jdx/mise:2026.12.12 /usr/local/bin/mise /usr/local/bin/mise

USER root

RUN apt-get update && apt-get install -y --no-install-recommends \
    lintian \
    rpm \
    build-essential \
    curl \
    && rm -rf /var/lib/apt/lists

ENV PATH="/home/vscode/.local/share/mise/shims:${PATH}"

USER vscode
