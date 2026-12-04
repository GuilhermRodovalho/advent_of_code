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

    for (i, row) in field.cells.iter().enumerate() {
        for (j, element) in row.iter().enumerate() {
            if *element == '.' {
                continue;
            }

            let sides = identify_sides(&field, i, j);
            if let Some(sides) = sides {
                let squares = verifiy_matches(&field, &sides, (i, j));
                total_squares += squares;
            }
        }
    }

    println!("result {}", total_squares);
}

fn identify_sides(field: &Field, i: usize, j: usize) -> Option<Vec<usize>> {
    let mut possible_options = Vec::new();
    for (position, element) in field.cells.get(i).unwrap().iter().enumerate() {
        if position <= j {
            continue;
        }
        if *element == '#' {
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

        if *field
            .cells
            .get(position.0 + side_length)
            .unwrap()
            .get(position.1)
            .unwrap()
            == '#'
            && *field
                .cells
                .get(position.0 + side_length)
                .unwrap()
                .get(position.1 + side_length)
                .unwrap()
                == '#'
        {
            matches += 1;
        }
    }

    matches
}
