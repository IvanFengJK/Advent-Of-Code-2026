#!/usr/bin/env bash
# Usage: scripts/new-day.sh DAY
# Creates src/bin/dayNN.rs from a template, an empty examples/dayNN.txt for the
# puzzle's example, and downloads the input.
set -euo pipefail

day="${1:?usage: new-day.sh DAY}"
root="$(cd "$(dirname "$0")/.." && pwd)"
nn="$(printf '%02d' "$((10#$day))")"
file="$root/src/bin/day$nn.rs"

if [[ -e "$file" ]]; then
  echo "$file already exists" >&2
  exit 1
fi

cat > "$file" <<RS
use aoc2026::read_input;

fn part1(input: &str) -> usize {
    input.lines().count()
}

fn part2(input: &str) -> usize {
    input.lines().count()
}

fn main() {
    let input = read_input($((10#$day)));
    println!("part 1: {}", part1(&input));
    println!("part 2: {}", part2(&input));
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = include_str!("../../examples/day$nn.txt");

    #[test]
    fn example_part1() {
        assert_eq!(part1(EXAMPLE), 0);
    }

    #[test]
    fn example_part2() {
        assert_eq!(part2(EXAMPLE), 0);
    }
}
RS
touch "$root/examples/day$nn.txt"
echo "created $file"
"$root/scripts/fetch-input.sh" "$day"
