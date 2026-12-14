
use std::fs;

pub fn read_lines(filename: &str) -> Vec<String> {
    let path = format!("inputs/{filename}.txt");
    fs::read_to_string(path).unwrap()
        .split("\n").map(|l| l.to_string()).collect()
}

pub fn read_line(filename: &str) -> String {
    let path = format!("inputs/{filename}.txt");
    fs::read_to_string(path).unwrap()
}