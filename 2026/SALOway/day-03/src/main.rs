use std::error::Error;
use std::fs::read;

fn main() -> Result<(), Box<dyn Error>> {
    let path = "input.txt";
    let input = match read(path) {
        Ok(text) => text,
        Err(e) => return Err(format!("Error reading the file: {e}").into()),
    };

    println!("# is {} and . is {}", b'#', b'.');

    let mut dimension = 0;
    for &byte in input.iter() {
        if byte == b'\n' {
            break;
        }
        dimension += 1;
    }

    println!("dimension {dimension}");
    let mut square_count = 0;
    for x in 0..(dimension - 1) {
        for y in 0..(dimension - 1) {
            let limit = if x > y { dimension - x } else { dimension - y };
            for radius in 1..(limit) {
                // println!("({x}, {y}) radius {radius} limit {limit}");
                let r_y = y + radius;
                let r_x = x + radius;
                let left_up = dimension * y + x + y;
                let right_up = dimension * y + r_x + y;
                let left_bottom = dimension * r_y + x + r_y;
                let right_bottom = dimension * r_y + r_x + r_y;
                if input[left_up] == b'#'
                    && input[right_up] == b'#'
                    && input[left_bottom] == b'#'
                    && input[right_bottom] == b'#'
                {
                    square_count += 1;
                }
            }
        }
    }

    println!("Total squares: {square_count}");

    Ok(())
}
