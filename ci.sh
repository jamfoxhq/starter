#!/bin/sh
# What CI runs, and what to run before pushing: formatting and clippy over the workspace, with the
# Rust that jamfox ships, then every test in the sandbox.
set -eu
cd "$(dirname "$0")"

env=$(jamfox toolchain env)
eval "$env"

cargo fmt --check
cargo clippy --workspace --all-targets --locked -- -D warnings
jamfox test .
