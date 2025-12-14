# AOC justfile.

# List directives.
[private]
default:
    @just --list

# Set up dependencies.
setup:
    rustup default stable
    rustup component add rust-std-x86_64-unknown-linux-musl

# # Install locally.
# install:
#     cargo install --path ./crates/slipstream-cli

# Run aoc.
aoc year day part="1":
    cargo run --bin puzzles-impl -- aoc {{year}}/{{day}} run --part={{part}}

# Test.
aoc-test year day part="1":
    cargo run --bin puzzles-impl -- aoc {{year}}/{{day}} test --part={{part}} --verbose
    @# RUST_LOG=trace cargo run --bin puzzles-impl -- # --debug -c ./examples/config/slipstream.toml config export slipstream ./test/slipstream.export.toml
    @# RUST_LOG=trace cargo test -- --nocapture

# # Build (mostly) static release for many versions of linux.
# build-many:
#     # This is a hacky build while sqlx figures out how to disable sqlite fts to support musl.
#     # Req: rustup component add rust-std-x86_64-unknown-linux-musl
#     # cargo build --package slipstream --target x86_64-unknown-linux-gnu --release
#     # patchelf --set-interpreter /usr/lib64/ld-linux-x86-64.so.2 target/x86_64-unknown-linux-gnu/release/slipstream
#     # patchelf --set-interpreter /lib64/ld-linux-x86-64.so.2 target/x86_64-unknown-linux-gnu/release/slipstream
#     cargo zigbuild --package slipstream-cli --target x86_64-unknown-linux-gnu.2.32 --release
