

// #![allow(unused)]

use std::collections::HashSet;
use std::fmt;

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
    let data = data();
    let ops = parse(&data)?;

    let mut res = press(&ops, 0, 2, Vec::new())?;
    // println!("  Total: {total}");
    // println!("Matches: {:#?}", total);

    // res.sort_by(|a, b| a.0.cmp(&b.0));
    res.sort_by_key(|r| r.0);
    res.dedup_by_key(|r| r.0);

    for r in &res {
        print!("{}: ", r.0);
        for b in &r.1 {
            print!("{}", b);
        }
        println!();
    }

    let total = res.iter().fold(0, |s, a| s + a.0);
    println!("  Total: {total}");

    Ok(())
}

fn part2() -> Result<(), String> {
    let data = data();
    let ops = parse(&data)?;

    let mut res = press_nl(&ops, 0, Vec::new(), &mut HashSet::new())?;

    res.sort_by_key(|r| r.0);
    res.dedup_by_key(|r| r.0);

    // for r in &res {
    //     print!("{}: ", r.0);
    //     for b in &r.1 {
    //         print!("{}", b);
    //     }
    //     println!();
    // }

    let total = res.iter().fold(0, |s, a| s + a.0);
    println!("  Total: {total}");

    Ok(())
}

fn press(ops: &[ButtonType], v: u32, rem_depth: u32, pressed: Vec<ButtonType>) -> Result<Vec<(u32, Vec<ButtonType>)>, String> {
    // let mut res = 0;
    let mut res = Vec::new();

    for op in ops {
        let nv = v;
        let r = apply(nv, op)?;
        if r > 0 {
            let mut n_pressed = pressed.clone();
            n_pressed.push(op.clone());
            res.push((r, n_pressed.clone()));
            if rem_depth > 0 {
                let ns = press(ops, r, rem_depth - 1, n_pressed)?;
                res.append(&mut ns.clone());
                // res += ns;
            }
            // else {
                // res.push((r, n_pressed));
                // res += r;
            // }
        }
    }

    Ok(res)
}

fn press_nl(ops: &[ButtonType], v: u32, pressed: Vec<ButtonType>, work_list: &mut HashSet<u32>) -> Result<Vec<(u32, Vec<ButtonType>)>, String> {
    let mut res = Vec::new();

    for op in ops {
        let nv = v;
        let r = apply(nv, op)?;
        if r > 0 && r < 10000 && !work_list.contains(&r) {
            // println!("Adding {} to work_list", r);
            work_list.insert(r);
            // let mut n_pressed = pressed.clone();
            // n_pressed.push(op.clone());
            // res.push((r, n_pressed.clone()));
            res.push((r, Vec::new()));

            // let ns = press_nl(ops, r, n_pressed, work_list)?;
            let ns = press_nl(ops, r, Vec::new(), work_list)?;
            res.append(&mut ns.clone());
        }
    }

    Ok(res)
}


fn parse(input: &str) -> Result<Vec<ButtonType>, String> {
    let toks: Vec<&str> = input.split(' ').collect();
    let mut res = Vec::new();
    for tok in toks {
        if let Some(tt) = tok.strip_prefix('[')
                && let Some(bare) = tt.strip_suffix(']') {
            if bare == "bksp" {
                res.push(ButtonType::Bksp);
            }
            else if bare == "oct" {
                res.push(ButtonType::Octal);
            }
            else if bare.contains("->") {
                if bare.len() != 4 { return Err(format!("Invalid Replace: {tok}"))}
                let l: u8 = bare.chars().next().unwrap()
                        .to_string()
                        .parse::<u8>().map_err(|_| "Failed to parse L in Replace".to_string())?;
                let r: u8 = bare.chars().nth(3).unwrap()
                        .to_string()
                        .parse::<u8>().map_err(|_| "Failed to parse R in Replace".to_string())?;

                res.push(ButtonType::Replace(l, r));
            }
            else if let Some(vs) = bare.strip_prefix('/') {
                let d = vs.parse().map_err(|_| "Failed to parse for Divide".to_string())?;
                res.push(ButtonType::Divide(d));
            }
            else if let Some(vs) = bare.strip_prefix('*') {
                let m = vs.parse().map_err(|_| "Failed to parse for Multiply".to_string())?;
                res.push(ButtonType::Multiply(m));
            }
            else {
                let v = bare.parse().map_err(|_| "Failed to parse for Append".to_string())?;
                res.push(ButtonType::Append(v));
            }
        }
    }

    Ok(res)
}

fn apply(input: u32, button: &ButtonType) -> Result<u32, String> {
    match button {
        ButtonType::Append(a) => {
            let mut r = input.to_string();
            r.push_str(&a.to_string());
            r.parse().map_err(|_| "Failed to parse after Append".to_string())
        },
        ButtonType::Multiply(m) => {
            Ok(input * *m as u32)
        },
        ButtonType::Divide(d) => {
            Ok(input / *d as u32)
        },
        ButtonType::Replace(a, b) => {
            let r = input.to_string()
                    .replace(&a.to_string(), &b.to_string());
            r.parse().map_err(|_| "Failed to parse after Replace".to_string())
        },
        ButtonType::Octal => {
            let octal = format!("{:o}", input);
            octal.parse().map_err(|_| "Failed to parse after Octal".to_string())
        },
        ButtonType::Bksp => {
            let rs = input.to_string();
            let r = rs[0..rs.len() - 1].to_string();
            if r.is_empty() {
                Ok(0)
            }
            else {
                r.parse().map_err(|_| "Failed to parse after Bksp".to_string())
            }
        },
    }
}

fn test_data() -> String {
    "[9] [*9] [/2] [1->9] [oct] [bksp]".to_string()
}

fn data() -> String {
    util::read_line("day5")
}

#[derive(Debug, Clone)]
enum ButtonType {
    Append(u8),
    Multiply(u8),
    Divide(u8),
    Replace(u8, u8),
    Octal,
    Bksp
}

impl fmt::Display for ButtonType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let i = match self {
            ButtonType::Append(a) => a.to_string(),
            ButtonType::Multiply(m) => format!("*{m}"),
            ButtonType::Divide(d) => format!("/{d}"),
            ButtonType::Replace(a, b) => format!("{a}->{b}"),
            ButtonType::Octal => "oct".to_string(),
            ButtonType::Bksp => "bksp".to_string(),
        };

        write!(f, "[{i}]")
    }
}
