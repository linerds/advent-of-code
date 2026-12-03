use std::collections::HashSet;
use std::error::Error;
use std::fs::read;

#[derive(Clone, Copy, Hash, PartialEq, Eq)]
struct Square {
    pub p: [usize; 4],
}

// NOTE: For debugging
struct Example {
    pub id: usize,
    pub path: String,
    pub dimension: usize,
    pub squares: Vec<Square>,
    pub data: Vec<u8>,
}

fn to_real_idx(x: usize, y: usize, dim: usize) -> usize {
    // Add entire row(s) lengt(s), including new line symbols,
    // and add it to the column index.
    const NEW_LINE_CHAR_OFFSET: usize = 1;
    y * (dim + NEW_LINE_CHAR_OFFSET) + x
}

// NOTE: For debugging (or displaying, if you wish, but it will suck on big matricies)
fn debug_display(data: &Vec<u8>, dimension: usize, square: Option<&Square>) {
    let sub = vec!['₀', '₁', '₂', '₃', '₄', '₅', '₆', '₇', '₈', '₉'];

    print!("  ");
    for idx in 0..(dimension + 1) {
        print!("{idx}    ");
    }
    println!();

    for y in 0..(dimension + 1) {
        print!("{y} ");
        for x in 0..(dimension + 1) {
            let idx = x + y * (dimension + 1);
            if idx >= data.len() {
                break;
            }
            let mut reset_color = false;
            if let Some(square) = square {
                if square.p.contains(&idx) {
                    print!("\x1b[31m");
                }
                reset_color = true;
            }
            match data[idx] {
                b'#' => print!("#"),
                b'.' => print!("."),
                b'\n' => print!("\\n"),
                c => print!("{}", c),
            }
            if idx > 9 {
                let reminder = idx % 10;
                let div = (idx - reminder) / 10;
                print!("{}{}  ", sub[div], sub[reminder]);
            } else {
                print!("{}   ", sub[idx]);
            }
            if reset_color {
                print!("\x1b[0m");
            }
        }
        println!();
    }
}

fn find_squares(input: &Vec<u8>, dimension: usize) -> Result<Vec<Square>, Box<dyn Error>> {
    let mut squares = HashSet::new();
    let search_area_size = dimension - 1; // 5 - 1 = 4
    for y_0 in 0..search_area_size {
        for x_0 in 0..search_area_size {
            let base = to_real_idx(x_0, y_0, dimension);
            if input[base] != b'#' {
                continue;
            }

            // Distance(s) from the current cell to the edge(s).
            let max_r_x = dimension - x_0;
            let max_r_y = dimension - y_0;

            for r_x in 0..(max_r_x) {
                for r_y in 0..(max_r_y) {
                    let y_will_go_out_of_bounds = r_x + r_y >= max_r_y;

                    if y_will_go_out_of_bounds {
                        break;
                    }

                    let self_pointing_radius = r_x == 0 && r_y == 0;

                    if self_pointing_radius {
                        continue;
                    }

                    let x_2_will_become_negative = r_y > x_0 + r_x;
                    let x_3_will_become_negative = r_x + r_y > x_0 + r_x;
                    let y_3_will_become_negative = r_y > y_0 + r_y + r_x;

                    if x_2_will_become_negative
                        || x_3_will_become_negative
                        || y_3_will_become_negative
                    {
                        continue;
                    }

                    let x_1 = x_0 + r_x;
                    let x_2 = x_1 - r_y;
                    let x_3 = x_2 - r_x;

                    let y_1 = y_0 + r_y;
                    let y_2 = y_1 + r_x;
                    let y_3 = y_2 - r_y;

                    let right_up = to_real_idx(x_1, y_1, dimension);
                    let left_bottom = to_real_idx(x_2, y_2, dimension);
                    let right_bottom = to_real_idx(x_3, y_3, dimension);

                    if input[right_up] == b'#'
                        && input[left_bottom] == b'#'
                        && input[right_bottom] == b'#'
                    {
                        let mut positions = [base, right_up, left_bottom, right_bottom];
                        positions.sort_unstable();
                        let sqaure = Square { p: positions };
                        squares.insert(sqaure);
                    }
                }
            }
        }
    }

    Ok(squares.into_iter().collect())
}

fn main() -> Result<(), Box<dyn Error>> {
    let path = String::from("input.txt");
    let input = match read(&path) {
        Ok(text) => text,
        Err(e) => return Err(format!("Error reading the file: {e}").into()),
    };

    let mut dimension = 0;
    for &byte in input.iter() {
        if byte == b'\n' {
            break;
        }
        dimension += 1;
    }

    let squares = find_squares(&input, dimension)?;

    println!("Total squares: {}", squares.len());

    // let mut examples = vec![];
    // for n in 1..9 {
    //     let example = Example {
    //         id: n,
    //         path: format!("example_input_{}.txt", n),
    //         dimension: 0,
    //         squares: vec![],
    //         data: vec![],
    //     };
    //     examples.push(example);
    // }

    // for example in examples.iter_mut() {
    //     let input = match read(&example.path) {
    //         Ok(text) => text,
    //         Err(e) => return Err(format!("Error reading the file: {e}").into()),
    //     };

    //     let mut dimension = 0;
    //     for &byte in input.iter() {
    //         if byte == b'\n' {
    //             break;
    //         }
    //         dimension += 1;
    //     }

    //     example.dimension = dimension;
    //     example.squares = find_squares(&input, dimension)?;
    //     example.data = input;
    // }

    // debug_display(&input, dimension, None);
    // for example in examples.iter() {
    //     println!("Example: {}", example.id);
    //     debug_display(&example.data, example.dimension, None);
    //     println!("Total squares: {}", example.squares.len());
    //     println!();
    // }

    // println!("=============");

    // let problematic_example = &examples[4];
    // for square in problematic_example.squares.iter() {
    //     //
    //     debug_display(
    //         &problematic_example.data,
    //         problematic_example.dimension,
    //         Some(square),
    //     );
    // }

    Ok(())
}

// Now, going through all the cells, from top-to-bottom and from left-to-right,
// you want to ignore all non-# cells. You also want to ignore edges, as there's
// no square there, only lines. The cell you will find will be a base.
//
// Let's take example input 11. Each row is y, each column is x.
//   0 1 2 3 4
// 0 . # . . .
// 1 . . . . #
// 2 . . . . .
// 3 # . . . .
// 4 . . . # .
//
// Take a look at row 0. You can see that your target cell is at column 2.
// Assume that -x and -y cells relative to the base where already checked.
// You don't know what the values of other columns in the row yet.
// You want to find the greatest radius you could use to lookup them, without
// going out of bounds.
// The same is true for rows.
// To get it, you just substract the current position from the dimension to
// find how far is the edge of the matrix.

// Since you read all the characters, the real indexes are shifted. To get the
// real index you need to add the index of the row.

// First, find the dimensions of the square matrix,
// which the input is.

// Pattern:
// x_1 = x_0 + r_x
// x_2 = x_1 - r_y
// x_3 = x_2 - r_x
// x_0 = x_3 + r_y
// Rule: x_0, x_1, x_2, x_3 >= 0, thus
// 1. r_y <= x_0 + r_x
// 2. r_x <= x_2 = x_1 - r_y = x_0 + r_x - r_y
//
// Pattern:
// y_1 = y_0 + r_y
// y_2 = y_1 + r_x
// y_3 = y_2 - r_y
// y_0 = y_3 - r_x
// Rule: y_0, y_1, y_2, y_3 >= 0, thus
// 1. r_y <= y_0 + r_y + r_x
// 2. r_x <= y_0 + r_x
