use aoc2026::read_input;
use std::collections::HashMap;

fn sorted_counts(input_ref: &str) -> Vec<(i32, usize)> {
    let mut counts = HashMap::new();
    for line_ref in input_ref.lines() {
        let number: i32 = line_ref.parse().unwrap();
        *counts.entry(number).or_insert(0) += 1;
    }
    let mut sorted: Vec<(i32, usize)> = counts.into_iter().collect();
    sorted.sort_by_key(|&(number, count)| (count, number));
    sorted
}

fn part1(sorted_ref: &[(i32, usize)]) -> usize {
    sorted_ref
        .iter()
        .rev()
        .take(3)
        .map(|&(num, _)| num as usize)
        .product()
}

fn part2(sorted_ref: &[(i32, usize)]) -> usize {
    sorted_ref
        .iter()
        .take(3)
        .map(|&(num, _)| num as usize)
        .product()
}

fn main() {
    let input = read_input(1);
    let sorted = sorted_counts(&input);
    println!("part 1: {}", part1(&sorted));
    println!("part 2: {}", part2(&sorted));
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = include_str!("../../examples/day01.txt");

    #[test]
    fn example_part1() {
        let sorted_counts = sorted_counts(EXAMPLE);
        assert_eq!(part1(&sorted_counts), 186276);
    }

    #[test]
    fn example_part2() {
        let sorted_counts = sorted_counts(EXAMPLE);
        assert_eq!(part2(&sorted_counts), 193050);
    }
}
