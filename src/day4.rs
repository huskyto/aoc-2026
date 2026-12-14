
#![allow(unused)]

use crate::util;


const VARS: [char; 6] = ['r', 'o', 'y', 'g', 'b', 'v'];

pub fn run() -> Result<(), String> {
    println!("Part 1: ");
    part1().map_err(|e| format!("Part1 failed: {e}"))?;
    println!("------");
    println!("Part 2: ");
    part2().map_err(|e| format!("Part2 failed: {e}"))?;

    Ok(())
}

fn part1() -> Result<(), String> {
    let data = data();
    let res = shortest_matches(&data);

    let total = res.iter().map(|m| m.len()).sum::<usize>();
    // println!("Res: {:#?}", res);
    println!("  Total: {total}");

    Ok(())
}

fn part2() -> Result<(), String> {
    let data = data();

    let glued_data = data.concat();
    let res = shortest_matches(&[glued_data]);

    // println!("Res: {:#?}", res);

    let total = res.iter().map(|m| m.len()).sum::<usize>();
    println!("  Total: {total}");

    Ok(())
}

fn shortest_matches(data: &[String]) -> Vec<String> {
    let mut res = Vec::new();

    for line in data {
        let mut matcher: Vec::<char> = Vec::new();
        let line_chars: Vec<char> = line.chars().collect();
        for c in &line_chars {
            matcher.push(*c);

            if let Some(matched) = match_with_variations(&matcher, &line_chars) {
                res.push(matched);
                break;
            }
        }
    }

    res
}

fn match_with_variations(raw_matcher: &[char], line: &[char]) -> Option<String> {
    let collapsed = collapse(raw_matcher, line)?;

    let replaced: Vec<char> = collapsed.iter()
            .map(|&c| if c == '?' { 'r' } else { c })
            .collect();

    if does_match(&replaced, line) {
        Some(replaced.iter().collect())
    }
    else {
        None
    }
}

fn does_match(matcher: &[char], line: &[char]) -> bool {
    let iters = line.len() / matcher.len() + 1;

    for it in 0..iters {
        let delta = it * matcher.len();
        for (ci, &match_c) in matcher.iter().enumerate() {
            let line_i = delta + ci;
            if line_i >= line.len() { break; }
            let lc = line[line_i];
            if lc == '?' { continue; }
            if lc != match_c {
                return false;
            }
        }
    }

    true
}

#[allow(clippy::needless_range_loop)]
fn collapse(raw_matcher: &[char], line: &[char]) -> Option<Vec<char>> {
    let iters = line.len() / raw_matcher.len() + 1;
    let mut res = raw_matcher.to_vec();

    for it in 0..iters {
        let delta = it * raw_matcher.len();
        for ci in 0..raw_matcher.len() {
            let line_i = delta + ci;
            if line_i >= line.len() { break; }

            let lchar = line[line_i];

            if lchar == '?' { continue; }

            if res[ci] == '?' {
                res[ci] = lchar;
            }

            if lchar != res[ci] {
                return None;
            }
        }
    }

    Some(res)
}

fn data() -> Vec<String> {
    util::read_lines("day4")
}

fn test_data() -> Vec<String> {
//     r"rgbrgbrgbr
// ?rv
// o??v???y
// ??bg?v??
// ??b?????
// ???"
r"rro??
?g
?g???
??r?????
??g?
??
yy?v?o
???v
b?g??
?y??v?or
????r?o
??
?????
?r??v?r"
.lines().map(|l| l.to_string()).collect()
}