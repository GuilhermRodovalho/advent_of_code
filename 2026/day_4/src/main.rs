use std::{collections::hash_map::HashMap, fs};

fn main() {
    let input = fs::read_to_string("input.txt").unwrap();

    // part 1
    let mut result = 0;
    for line in input.lines() {
        let repeats = count_repeats(line);
        result += repeats;
    }
    println!("{result}");

    // part 2
    let input: String = input.lines().collect();
    println!("{}", count_repeats(&input));
}

fn count_repeats(line: &str) -> usize {
    let letters_positions: Vec<_> = line
        .chars()
        .enumerate()
        .filter(|(_, c)| c != &'?')
        .collect();

    let mut p = 1;

    loop {
        let mut conflict = false;
        let mut occupied_positions = HashMap::new();
        for (position, c) in &letters_positions {
            let module = position % p;
            if occupied_positions
                .get(&module)
                .is_some_and(|inside| inside != &c)
            {
                conflict = true;
                break;
            }
            occupied_positions.insert(module, c);
        }
        if !conflict {
            break;
        }
        p += 1;
    }

    p
}
