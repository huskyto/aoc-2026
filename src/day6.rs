

// #![allow(unused)]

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

    let mut parsed = parse(&data)?;

    // parsed.sort_by(|a, b| a.links.len().cmp(&b.links.len()));
    // // println!("Parsed: {:#?}", parsed);
    // println!("Parsed: ");
    // for p in parsed {
    //     println!("  {p}");
    // }

    let middle = res_board(&mut parsed)?;

    println!("  Middle: {middle}");

    Ok(())
}

fn part2() -> Result<(), String> {

    Ok(())
}

fn res_board(nodes: &mut [Node]) -> Result<u32, String>{
    let usable_len = nodes.iter().filter(|n| !n.links.is_empty()).count();
    let side = (usable_len as u32).isqrt();
    let mid = side / 2;

    let mut board = Vec::new();
    for _ in 0..side {
        let row = vec![0; side as usize];
        board.push(row);
    }

    let corner = get_first_corner_idx(nodes);
    nodes[corner as usize].placed = true;

    board[0][0] = corner;

    // build first row
    let mut prev = corner;
    for i in 1..side {
        // print!("{:>4} ", prev);
        let next = get_next_lowest(prev, nodes)
                .ok_or("No next lowest")?;
        board[i as usize][0] = next;
        nodes[next as usize].placed = true;
        prev = next;
    }
    // println!();

    // build other rows.
    // let line = 1;
    for line in 1..side as usize {
        // prev = corner;
        prev = board[0][line - 1];

        let next = get_next_lowest(prev, nodes)
                .ok_or("No next lowest for new line")?;
        board[0][line] = next;
        nodes[next as usize].placed = true;
        prev = next;

            // Fill first
        for i in 1..side {
            // print!("{:>4} ", prev);
            let top = board[i as usize][line - 1];
            let next = get_next_common(prev, top, nodes)
                    .ok_or(format!("No next common for: {}, {}", prev, top))?;

            if line == mid as usize && i == mid {
                return Ok(next);
            }

            board[i as usize][line] = next;
            nodes[next as usize].placed = true;
            prev = next;
        }
        // println!();
    }

    // for j in 0..side {
    //     for i in 0..side {
    //         print!("{} ", board[i as usize][j as usize])
    //     }
    //     println!()
    // }

    Err("Finished and didn't find the result".to_string())
}

fn get_first_corner_idx(nodes: &[Node]) -> u32 {
    nodes.iter()
            .find(|n| n.links.len() == 2)
            .expect("Couldn't find first corner").val
}

fn get_next_lowest(c: u32, nodes: &[Node]) -> Option<u32> {
    let links = &nodes[c as usize].links;
    let mut low: Option<(u32, usize)> = None;
    for &l in links {
        let n = &nodes[l as usize];
        if n.placed { continue; }
        if let Some(c_low) = low {
            if n.links.len() < c_low.1 {
                low = Some((l, n.links.len()))
            }
        }
        else {
            low = Some((l, n.links.len()))
        }

    }

    low.map(|l| l.0)
}

fn get_next_common(left: u32, top: u32, nodes: &[Node]) -> Option<u32> {
    let left_links: Vec<u32> = nodes[left as usize].links.iter()
            .map(|l| &nodes[*l as usize])
            .filter(|n| !n.placed)
            .map(|n| n.val)
            .collect();

    let top_links: Vec<u32> = nodes[top as usize].links.iter()
            .map(|l| &nodes[*l as usize])
            .filter(|n| !n.placed)
            .map(|n| n.val)
            .collect();

    left_links.into_iter().find(|&l| top_links.contains(&l))
}

fn parse(data: &str) -> Result<Vec<Node>, String> {
    let mut res = Vec::new();
    let lines: Vec<&str> = data.lines().collect();

    for line in lines {
        let mut split = line.split('-');
        let ns = split.next().ok_or_else(|| format!("Failed to parse line: {}", line))?;
        let n: u32 = ns.parse().map_err(|_| format!("Failed to parse number: {}", ns))?;
        let rs = split.next().ok_or_else(|| format!("Failed to parse line: {}", line))?;
        let links: Vec<u32> = rs.split(',')
                .map(|ls| 
                    ls.parse::<u32>().unwrap_or_else(|_| panic!("Failed to parse number: {}", ls))
                ).collect();

        wire_if_needed(n, &links, &mut res);
    }

    Ok(res)
}

fn wire_if_needed(n: u32, vals: &[u32], res: &mut Vec<Node>) {
    let max_size = *vals.iter().max().unwrap().max(&n);
    grow_to_size(max_size as usize, res);
    for &v in vals {
        if !res[n as usize].links.contains(&v) {
            res[n as usize].links.push(v);
        }

        if !res[v as usize].links.contains(&n) {
            res[v as usize].links.push(n);
        }
    }
}

fn grow_to_size(size: usize, res: &mut Vec<Node>) {
    if size >= res.len() {
        for idx in res.len()..size + 1 {
            res.push(Node::new(idx as u32));
        }
    }
}

fn data() -> String {
    util::read_line("day6")
}

fn test_data() -> String {
    r"7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3".to_string()
}

struct Node {
    pub val: u32,
    pub placed: bool,
    pub links: Vec<u32>
}
impl Node {
    pub fn new(val: u32) -> Self {
        Self { val, placed: false, links: Vec::new() }
    }
}
impl fmt::Display for Node {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let links = self.links.iter()
                .map(|l| l.to_string())
                .collect::<Vec<String>>()
                .join(", ");
        write!(f, "[{}] : {}", self.val, links)
    }
}
