#!/usr/bin/env bash
# Usage: scripts/fetch-input.sh DAY [YEAR]
# Downloads your puzzle input to inputs/dayNN.txt using AOC_SESSION from .env.
set -euo pipefail

day="${1:?usage: fetch-input.sh DAY [YEAR]}"
year="${2:-2026}"
root="$(cd "$(dirname "$0")/.." && pwd)"

if [[ -f "$root/.env" ]]; then
  set -a; source "$root/.env"; set +a
fi
: "${AOC_SESSION:?AOC_SESSION is not set; copy .env.example to .env and fill it in}"

out="$root/inputs/day$(printf '%02d' "$day").txt"
if [[ -s "$out" ]]; then
  echo "$out already exists, skipping"
  exit 0
fi

curl --fail --silent --show-error \
  --cookie "session=$AOC_SESSION" \
  --user-agent "aoc-rust-learning-repo (personal use)" \
  "https://adventofcode.com/$year/day/$((10#$day))/input" \
  --output "$out"
echo "saved $out"
