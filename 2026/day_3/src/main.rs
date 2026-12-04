use std::fs::{self};

use std::str::FromStr;

#[derive(Debug)]
pub struct Field {
    cells: Vec<Vec<char>>,
}

#[derive(Debug)]
pub enum ParseFieldError {
    Empty,
    RaggedRow {
        line: usize,
        expected: usize,
        found: usize,
    },
}

impl Field {
    fn is_tree(&self, i: isize, j: isize) -> bool {
        if i < 0
            || j < 0
            || i > self.cells.len() as isize
            || j > self.cells.first().unwrap().len() as isize
        {
            return false;
        }

        return *self.cells.get(i as usize).unwrap().get(j as usize).unwrap() == '#';
    }
}

impl FromStr for Field {
    type Err = ParseFieldError;

    fn from_str(input: &str) -> Result<Self, Self::Err> {
        let cells: Vec<Vec<char>> = input.lines().map(|l| l.chars().collect()).collect();

        let width = cells.first().ok_or(ParseFieldError::Empty)?.len();
        if let Some((line, row)) = cells.iter().enumerate().find(|(_, r)| r.len() != width) {
            return Err(ParseFieldError::RaggedRow {
                line,
                expected: width,
                found: row.len(),
            });
        }

        Ok(Field { cells })
    }
}

fn main() {
    let input: String = fs::read_to_string("input.txt").unwrap().trim().into();

    let field: Field = input.parse().unwrap();
    let mut total_squares = 0;

    // part 1
    for (i, row) in field.cells.iter().enumerate() {
        for (j, element) in row.iter().enumerate() {
            if *element == '.' {
                continue;
            }

            let sides = identify_sides_on_same_row(&field, i, j);
            if let Some(sides) = sides {
                let squares = verifiy_matches(&field, &sides, (i, j));
                total_squares += squares;
            }
        }
    }

    println!("result {}", total_squares);
}

fn identify_sides_on_same_row(field: &Field, i: usize, j: usize) -> Option<Vec<usize>> {
    let mut possible_options = Vec::new();
    for (position, _) in field.cells.get(i).unwrap().iter().enumerate() {
        if position <= j {
            continue;
        }
        if field.is_tree(i as isize, position as isize) {
            possible_options.push(position);
        }
    }
    if possible_options.len() > 0 {
        return Some(possible_options);
    }
    None
}

fn verifiy_matches(field: &Field, sides: &Vec<usize>, position: (usize, usize)) -> usize {
    let mut matches = 0;
    for side in sides {
        let side_length = side - position.1;
        if field.cells.len() <= position.0 + side_length {
            continue;
        }

        if field.is_tree((position.0 + side_length) as isize, position.1 as isize)
            && field.is_tree(
                (position.0 + side_length) as isize,
                (position.1 + side_length) as isize,
            )
        {
            matches += 1;
        }
    }

    matches
}
