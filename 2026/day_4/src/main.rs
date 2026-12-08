use std::fs;

fn main() {
    let input = fs::read_to_string("input.txt").unwrap();

    // part 1
    let part1: usize = input.lines().map(count_repeats).sum();
    println!("{part1}");

    // part 2
    let joined: String = input.lines().collect();
    println!("{}", count_repeats(&joined));
}

fn count_repeats(line: &str) -> usize {
    let letters_positions: Vec<_> = line
        .bytes()
        .enumerate()
        .filter(|&(_, c)| c != b'?')
        .collect();

    (1..).find(|p| fits_period(&letters_positions, *p)).unwrap()
}

fn fits_period(known: &[(usize, u8)], period: usize) -> bool {
    let mut slots = vec![None; period];
    known.iter().all(|&(position, color)| {
        let slot = &mut slots[position % period];
        *slot.get_or_insert(color) == color
    })
}
