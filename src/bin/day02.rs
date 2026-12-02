use std::iter;

use aoc2026::read_input;

const COLORS: &str = "roygbv";

fn cost(from: usize, to: usize) -> usize {
    match (to + 6 - from) % 6 {
        0 => 6,
        n => n,
    }
}

fn part1(input: &str) -> usize {
    let chars: Vec<usize> = iter::once('r')
        .chain(input.trim().chars())
        .map(|c| COLORS.find(c).expect("invalid input"))
        .collect();
    chars.windows(2).map(|w| cost(w[0], w[1])).sum()
}

fn part2(input: &str) -> usize {
    let mut chars: Vec<usize> = iter::once('r')
        .chain(input.trim().chars())
        .map(|c| COLORS.find(c).expect("invalid input"))
        .collect();
    chars.sort_by_key(|&c| (6 - c) % 6);
    chars.windows(2).map(|w| cost(w[0], w[1])).sum()
}

fn main() {
    let input = read_input(2);
    println!("part 1: {}", part1(&input));
    println!("part 2: {}", part2(&input));
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = include_str!("../../examples/day02.txt");

    #[test]
    fn example_part1() {
        assert_eq!(part1(EXAMPLE), 16);
    }

    #[test]
    fn example_part2() {
        assert_eq!(part2(EXAMPLE), 25);
    }
}
