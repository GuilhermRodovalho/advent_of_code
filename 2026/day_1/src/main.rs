use std::{
    cmp::Reverse,
    collections::HashMap,
    fs::{self},
};

fn main() {
    let data = fs::read_to_string("input.txt").unwrap();

    let mut numbers: HashMap<i32, u64> = HashMap::new();
    for line in data.lines() {
        let number: i32 = line.parse().unwrap();

        *numbers.entry(number).or_insert(0) += 1;
    }

    let mut numbers: Vec<_> = numbers.into_iter().collect();
    numbers.sort_unstable_by_key(|&(n, c)| (Reverse(c), n));

    // first part
    let result: u64 = numbers.iter().take(3).map(|&(n, _)| n as u64).product();
    println!("{}", result);

    // second part
    let result: u64 = numbers
        .iter()
        .rev()
        .take(3)
        .map(|&(n, _)| n as u64)
        .product();
    println!("{}", result);
}
