use std::fs;

use std::str::FromStr;

#[derive(Debug)]
pub struct Field {
    cells: Vec<Vec<char>>,
}

type Point = (isize, isize);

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
    fn is_tree(&self, (row, col): Point) -> bool {
        let (Ok(row), Ok(col)) = (usize::try_from(row), usize::try_from(col)) else {
            return false;
        };
        self.cells.get(row).and_then(|r| r.get(col)) == Some(&'#')
    }

    fn trees(&self) -> Vec<Point> {
        self.cells
            .iter()
            .enumerate()
            .flat_map(|(row, cells)| {
                cells
                    .iter()
                    .enumerate()
                    .filter(|&(_, &cell)| cell == '#')
                    .map(move |(col, _)| (row as isize, col as isize))
            })
            .collect()
    }

    fn closes_square(&self, (ar, ac): Point, (br, bc): Point) -> bool {
        // d = B - A; rot(d) = (-dc, dr)
        let (rr, rc) = (-(bc - ac), br - ar);
        self.is_tree((ar + rr, ac + rc)) && self.is_tree((br + rr, bc + rc))
    }

    fn square_edges(&self) -> Vec<(Point, Point)> {
        let trees = self.trees();
        let mut edges = Vec::new();
        for (i, &a) in trees.iter().enumerate() {
            for &b in &trees[i + 1..] {
                // slice em vez de .skip(i+1).enumerate()
                if self.closes_square(a, b) {
                    edges.push((a, b));
                }
            }
        }
        edges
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
    let field: Field = fs::read_to_string("input.txt")
        .unwrap()
        .trim()
        .parse()
        .unwrap();

    // part 1
    let edges = field.square_edges();
    let aligned = edges.iter().filter(|((ar, _), (br, _))| ar == br).count();

    println!("result {aligned}");

    // part 2
    println!("result 2: {}", edges.len() / 2);
}
