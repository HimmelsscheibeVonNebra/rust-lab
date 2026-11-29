# Rust Lab for your own PC: the full toolchain with network access, for the
# labs the browser VM cannot run (external crates: rand, clap, serde,
# thiserror, tokio; weeks 9-15) -- and a much faster place for weeks 1-7.
#
#   docker compose up -d --build        (from the repository root; see setup.html)
#   docker compose exec lab bash
#
# RUST_TAG picks the official image (https://hub.docker.com/_/rust).
# "1-bookworm" follows the latest stable 1.x; pin a release for a whole
# semester with e.g.  RUST_TAG=1.100-bookworm docker compose build
ARG RUST_TAG=1-bookworm
FROM rust:${RUST_TAG}

# rustfmt and clippy (week 15), editors, and tools for the server labs
RUN rustup component add rustfmt clippy \
 && apt-get update \
 && apt-get install -y --no-install-recommends nano vim-tiny less netcat-openbsd python3 \
 && rm -rf /var/lib/apt/lists/*

# Download the crates the labs use into the image, so the first build in
# class does not depend on the classroom network.
COPY pc /opt/warm
RUN for manifest in /opt/warm/*/Cargo.toml; do cargo fetch --manifest-path "$manifest" || exit 1; done \
 && rm -rf /opt/warm

# The container may run as your own user id (LAB_UID in compose.yaml), so the
# places cargo writes to must be writable by anyone.
ENV HOME=/home/lab \
    CARGO_TARGET_DIR=/target \
    TZ=Asia/Seoul \
    LANG=C.UTF-8
RUN mkdir -p /home/lab /target /work \
 && chmod 1777 /home/lab /target \
 && chmod -R a+rwX /usr/local/cargo \
 && printf 'PS1="rust-lab(docker):\\w\\$ "\nalias ll="ls -l"\n' > /home/lab/.bashrc \
 && chmod 666 /home/lab/.bashrc

WORKDIR /work
CMD ["sleep", "infinity"]
