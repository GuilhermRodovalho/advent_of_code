use std::{
    collections::HashMap,
    fs::File,
    io::{BufRead, BufReader},
};

fn main() {
    let f = File::open("input.txt").unwrap();
    let file_reader = BufReader::new(f);

    let mut numbers = HashMap::new();
    for line in file_reader.lines() {
        let number: i32 = match line {
            Ok(v) => v.parse().unwrap(),
            Err(_) => break,
        };

        numbers
            .entry(number)
            .and_modify(|old| *old += 1)
            .or_insert(1);
    }

    let mut numbers: Vec<_> = numbers.iter().collect();
    numbers.sort_by(|a, b| b.1.cmp(a.1));

    // first part
    let mut result = 1;
    for k in numbers.iter().take(3) {
        println!("{}", k.0);
        result *= k.0;
    }
    println!("{}", result);

    // second part
    numbers.sort_by_key(|a| a.1);
    let mut result = 1;
    for k in numbers.iter().take(3) {
        println!("{}", k.0);
        result *= k.0;
    }
    println!("{}", result);
}
