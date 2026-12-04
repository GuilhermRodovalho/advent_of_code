use std::{
    cmp::Ordering::Greater,
    fs::{self},
};

fn main() {
    let input: String = fs::read_to_string("input.txt").unwrap().trim().into();

    println!("input: {}", input);

    let robot_path = "roygbv";
    let mut result = 0;
    let mut current_position = 1;

    // part one
    for char in input.chars() {
        if char == '\n' {
            break;
        }
        loop {
            result += 1;
            if char == robot_path.chars().nth(current_position).unwrap() {
                current_position += 1;
                current_position %= robot_path.len();
                break;
            }
            current_position += 1;
            current_position %= robot_path.len();
        }
    }
    println!("first result {}", result);
    // part two
    // I need to sort the input based on the following order r > v > b > g > y > o so the robot will
    // travel the furthest

    let mut input: Vec<char> = input.chars().collect();

    const PART_TWO_ORDER: &[u8] = b"rvbgyo";

    input.sort_unstable_by_key(|&c| PART_TWO_ORDER.iter().position(|&p| p == c as u8));

    println!("sorted input {:?}", input);
    let mut result = 0;
    let mut current_position = 1;

    // part one
    for char in input {
        if char == '\n' {
            break;
        }
        loop {
            result += 1;
            if char == robot_path.chars().nth(current_position).unwrap() {
                current_position += 1;
                current_position %= robot_path.len();
                break;
            }
            current_position += 1;
            current_position %= robot_path.len();
        }
    }

    println!("second {}", result)
}
