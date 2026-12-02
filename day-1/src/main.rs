use std::{
    collections::HashMap,
    fs::{self},
    io::{self},
};

fn main() -> io::Result<()> {
    let input = fs::read_to_string("input.txt")?;
    let mut counts = HashMap::<u64, usize>::new();

    for line in input.lines() {
        let id = line.trim().parse::<u64>().unwrap();
        *counts.entry(id).or_default() += 1;
    }

    let mut ranked: Vec<_> = counts.into_iter().collect();
    ranked.sort_unstable_by_key(|&(id, count)| (count, id));

    let part1: u64 = ranked.iter().rev().take(3).map(|&(id, _)| id).product();
    let part2: u64 = ranked.iter().take(3).map(|&(id, _)| id).product();

    println!("Part 1: {part1}");
    println!("Part 2: {part2}");

    Ok(())
}
