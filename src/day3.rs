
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
    let input = data();
    let field = translate(&input);
    let mut count = 0;

    let height = field.len();
    let width = field[0].len();

    for j in 0..height {
        for i in 0..width {
            if !field[j][i] { continue; }

            // Find trees to the right
            for i_r in (i + 1)..width {
                if !field[j][i_r] { continue; }

                // Found tree to the right. Does it square?
                let d = i_r - i;
                if j + d >= height { continue; }
                if field[j + d][i] && field[j + d][i_r] {
                    count += 1;
                }
            }
        }
    }

    println!("  Total squares: {count}");
    Ok(())
}

fn part2() -> Result<(), String> {
    let input = data();
    let field = translate(&input);
    let mut count = 0;

    let height = field.len();
    let width = field[0].len();

    for j in 0..height {
        for i in 0..width {
            if !field[j][i] { continue; }

            // Find trees to the right area
            for j2 in j..height {
                for i2 in (i + 1)..width {
                    if !field[j2][i2] { continue; }

                    // Found tree to the right. Does it rot-square?
                    let dx = i2 - i;    // always positive
                    let dy = j2 - j;


                    if j2 + dx >= height || j + dx >= height
                            || dy > i2 || dy > i
                            || i2 - dy >= width || i  - dy >= width {
                        continue;
                    }
                    
                    if field[j2 + dx][i2 - dy]  // p3
                            && field[j  + dx][i  - dy] {  // p4
                        count += 1;
                    }
                    
                    
                }
            }
        }
    }

    println!("  Total squares: {count}");
    Ok(())
}

fn translate(input: &str) -> Vec<Vec<bool>> {
    let mut res = Vec::new();
    for line in input.lines() {
        let mut row = Vec::<bool>::new();
        for c in line.chars() {
            row.push(c == '#');
        }

        res.push(row);
    }

    res
}

fn data() -> String {
    util::read_line("day3")
}

fn test_data() -> String {
    // "roygbv".to_string()
    // "vbgyor".to_string()    // wrong
    // "vvvvvv".to_string()
    // "obbvb".to_string()
// r"#...#
// .....
// ..#.#
// .....
// #.#.#".to_string()

// r"#.#.#
// .....
// #.#.#
// .....
// #.#.#".to_string()

// r"#####
// #####
// #####
// #####
// #####".to_string()

// r"..#....
// ....#..
// .#....#
// ...#...
// #....#.
// ..#....
// ....#..".to_string()

// r"#.###
// .##.#
// ##.##
// .#.#.
// .##.#".to_string()

r"#######
#######
#######
#######
#######
#######
#######".to_string()
}
