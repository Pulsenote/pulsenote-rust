#!/usr/bin/env bash
#
# Regenerate the Pulsenote data-plane client from the live OpenAPI spec.
#
# Only `src/apis/` and `src/models/` are taken from the generator output. The
# hand-written parts of the crate are kept as-is and NOT overwritten:
#
#   - src/client.rs   (ergonomic `Pulsenote` wrapper)
#   - src/lib.rs       (module wiring + re-exports)
#   - Cargo.toml       (crate metadata, keywords, categories, license)
#   - README.md, LICENSE
#   - .github/workflows/ (CI + publish)
#
# Run from the crate root. Requires Docker.
set -euo pipefail

SPEC_URL="${SPEC_URL:-https://pulsenote.eu/openapi.json}"
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
TMP="target/openapi-gen"

cd "$ROOT"
rm -rf "$TMP"
mkdir -p "$TMP"

# Same invocation used to produce the committed base.
docker run --rm -v "$PWD":/local openapitools/openapi-generator-cli:latest generate \
  -i "$SPEC_URL" \
  -g rust \
  -o "/local/$TMP" \
  --additional-properties=packageName=pulsenote,library=reqwest,supportAsync=true

# Take only the generated data-plane code.
rm -rf src/apis src/models
cp -R "$TMP/src/apis" src/apis
cp -R "$TMP/src/models" src/models

echo "Regenerated src/apis and src/models from $SPEC_URL."
echo "Review the diff, then run: cargo fmt && cargo build --all-targets && cargo clippy --all-targets -- -D warnings && cargo test"
