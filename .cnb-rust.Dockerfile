# Rust CI 镜像：预装 Tauri Linux 系统依赖，避免每个 Stage 重复 apt-get
FROM rust:latest

RUN apt-get update && apt-get install -y --no-install-recommends \
      pkg-config \
      libwebkit2gtk-4.1-dev \
      libayatana-appindicator3-dev \
      librsvg2-dev \
      libxdo-dev \
      libssl-dev \
      patchelf \
      build-essential \
 && rm -rf /var/lib/apt/lists/*

RUN rustup component add rustfmt clippy
