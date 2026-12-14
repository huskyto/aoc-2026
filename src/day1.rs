
#![allow(unused)]

use std::num::ParseIntError;

use crate::util;


pub fn run() -> Result<(), String> {
    println!("Part 1: ");
    part1().map_err(|e| format!("Part1 failed: {e}"))?;
    println!("------");
    println!("Part 2: ");
    part2().map_err(|e| format!("Part2 failed: {e}"))?;

    Ok(())
}

fn part1() -> Result<(), ParseIntError> {
    let mut data = data();

    data.sort();
    let mut grouped: Vec<&[String]> = data.chunk_by(|a, b| a == b).collect();
    grouped.sort_by_key(|b| std::cmp::Reverse(b.len()));

    println!("Top three: {}, {}, {}", grouped[0][0], grouped[1][0], grouped[2][0]);
    let mult = grouped[0][0].parse::<u32>()? * grouped[1][0].parse::<u32>()? * grouped[2][0].parse::<u32>()?;
    println!("Mult: {mult}");

    Ok(())
}

fn part2() -> Result<(), ParseIntError> {
    let mut data = data();

    data.sort();
    let mut grouped: Vec<&[String]> = data.chunk_by(|a, b| a == b).collect();
    grouped.sort_by_key(|a| a.len());

    println!("Top three: {}, {}, {}", grouped[0][0], grouped[1][0], grouped[2][0]);
    let mult = grouped[0][0].parse::<u32>()? * grouped[1][0].parse::<u32>()? * grouped[2][0].parse::<u32>()?;
    println!("Mult: {mult}");

    Ok(())
}

#[allow(unused)]
fn test_data() -> Vec<String> {
    r"57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76".split("\n").map(|l| l.to_string()).collect()
}

fn data() -> Vec<String> {
    util::read_lines("day1")
}
