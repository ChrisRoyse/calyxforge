# Verification image for Calyx-Forge / AutoSense.
# It rebuilds the binaries from the pinned lockfile and re-derives a finished
# bundle read-only. It does not contain run data, models or the GPU features
# (Lodestar kernel, Ward guard); mount the bundle at /work/var.
#
#   docker build -f release/Dockerfile -t autosense-verify .
#   docker run --rm --network none -v /path/to/var:/work/var:ro --tmpfs /tmp autosense-verify
FROM rust:1.95.0-bookworm
RUN apt-get update && apt-get install -y --no-install-recommends python3 clang libclang-dev cmake && rm -rf /var/lib/apt/lists/*
WORKDIR /work
COPY Cargo.toml Cargo.lock rust-toolchain.toml ./
COPY crates crates
RUN cargo build --release --locked --workspace --exclude autosense-kernel --exclude autosense-ward \
 && cargo test --release --locked --workspace --exclude autosense-kernel --exclude autosense-ward 2>&1 | grep -E "^test result|FAILED|panicked" | sort | uniq -c | tee /work/test_summary.txt \
 && ! grep -qE "FAILED|panicked" /work/test_summary.txt
COPY reproduce.sh ./
COPY scripts scripts
COPY py py
COPY code code
ENTRYPOINT ["./reproduce.sh", "verify-autosense"]
