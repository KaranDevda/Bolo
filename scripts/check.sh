#!/bin/sh
# Every fast check, side by side. Prints the output of whatever failed.
set -u
cd "$(dirname "$0")/.."
export PATH="$HOME/.cargo/bin:$PATH"
logs=$(mktemp -d)
trap 'rm -rf "$logs"' EXIT
run() { name=$1; shift; ("$@" >"$logs/$name.log" 2>&1 </dev/null && echo "ok    $name" || { echo "FAIL  $name"; touch "$logs/$name.failed"; }) & }
# One cargo job: parallel ones would only wait for each other's lock.
run rust sh -c 'cargo fmt --all --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace'
run gateway sh -c 'cd gateway && .venv/bin/ruff check --config pyproject.toml . ../evals && .venv/bin/ruff format --config pyproject.toml --check . ../evals && .venv/bin/mypy && .venv/bin/pytest -q . ../evals/voice'
run ui-types sh -c 'cd ui && pnpm check'
run ui-unit sh -c 'cd ui && pnpm test'
run ui-browser sh -c 'cd ui && pnpm shots'
wait
for failed in "$logs"/*.failed; do
  [ -e "$failed" ] || exit 0
  printf '\n== %s\n' "$(basename "$failed" .failed)"
  tail -60 "${failed%.failed}.log"
done
exit 1
