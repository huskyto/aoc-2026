
#![allow(unused)]

use crate::util;


pub fn run() -> Result<(), String> {
    println!("Part 1: ");
    part1().map_err(|e| format!("Part1 failed: {e}"))?;
    println!("------");
    println!("Part 2: ");
    part2().map_err(|e| format!("Part2 failed: {e}"))?;

    Ok(())
}

fn part1() -> Result<(), String> {
    let data = translate(&data())?;
    let total = total_traveled(data)?;

    println!("Total traveled: {total}");
    Ok(())
}

fn part2() -> Result<(), String> {
    let data = translate(&data())?;
    let maxed = maximize(data);
    let total = total_traveled(maxed)?;

    println!("Total traveled: {total}");
    Ok(())
}

fn total_traveled(data: Vec<u8>) -> Result<i32, String> {
    let mut current: i8 = 0;
    let mut total: i32 = 0;

    for next in data {
        let raw_dif = next as i8 - current;
        if raw_dif == 0 {
            total += 6;
        }
        else if raw_dif > 0 {
            current = next as i8;
            total += raw_dif as i32;
        }
        else {
            current = next as i8;
            total += 6 + raw_dif as i32;
        }
    }

    Ok(total)
}

fn maximize(data: Vec<u8>) -> Vec<u8> {
    let mut res: Vec<u8> = data.iter().map(|c| {
        if *c == 0 { 6 }
        else { *c }
    }).collect();

    res.sort();
    res.reverse();

    let res: Vec<u8> = res.iter().map(|c| {
        if *c == 6 { 0 }
        else { *c }
    }).collect();

    res
}

fn test_data() -> String {
    // "roygbv".to_string()
    // "vbgyor".to_string()    // wrong
    // "vvvvvv".to_string()
    // "obbvb".to_string()
    "roygbvroygbvroygbv".to_string()
}

fn data() -> String {
    util::read_line("day2")
}

fn translate(input: &str) -> Result<Vec<u8>, String> {
    let res: Vec<u8> = input.chars().map(|c| match c {
        'r' => 0,
        'o' => 1,
        'y' => 2,
        'g' => 3,
        'b' => 4,
        'v' => 5,
        _ => { println!("Invalid puzzle input"); 9 }
    })
    .collect();

    Ok(res)
}

