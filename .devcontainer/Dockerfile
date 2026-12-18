FROM mcr.microsoft.com/devcontainers/typescript-node:5-24-bookworm

USER root

RUN apt-get update && apt-get install -y --no-install-recommends \
    lintian \
    rpm \
    build-essential \
    curl \
    && rm -rf /var/lib/apt/lists

RUN corepack enable pnpm

USER node

RUN curl --fail --silent --show-error https://sh.rustup.rs --output /tmp/rustup-init.sh \
    && sh /tmp/rustup-init.sh -y --default-toolchain none \
    && rm /tmp/rustup-init.sh

ENV PATH="/home/node/.cargo/bin:${PATH}"
