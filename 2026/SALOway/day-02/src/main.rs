use std::error::Error;
use std::fs::read_to_string;

const DEBUG: bool = false;

fn debug_get_char(idx: i32) -> char {
    match idx {
        0 => 'r',
        1 => 'o',
        2 => 'y',
        3 => 'g',
        4 => 'b',
        5 => 'v',
        _ => 'X',
    }
}

fn total_distance(program: &str) -> Result<i32, Box<dyn Error>> {
    let mut current = 0;
    let mut total_distance = 0;
    for char in program.chars() {
        let next = match char {
            'r' => 0,
            'o' => 1,
            'y' => 2,
            'g' => 3,
            'b' => 4,
            'v' => 5,
            _ => return Err(format!("Unknown program instruction: {char:?}").into()),
        };

        if DEBUG {
            println!(
                "> Current: {} ({current}); Next: {} ({next}); Total: {total_distance}",
                debug_get_char(current),
                debug_get_char(next)
            );
        }

        const ALPHABET_SIZE: i32 = 6;
        let distance = if current < next {
            next - current
        } else {
            let distance_to_end = ALPHABET_SIZE - current;
            distance_to_end + next
        };

        total_distance += distance;
        current = (current + distance) % ALPHABET_SIZE;
        if DEBUG {
            println!("Added Distance: +{distance}");
        }
    }
    Ok(total_distance)
}

fn main() -> Result<(), Box<dyn Error>> {
    let path = "input.txt";
    let program = match read_to_string(path) {
        Ok(text) => text,
        Err(e) => return Err(format!("Error reading the file: {e}").into()),
    };

    let mut r = 0;
    let mut o = 0;
    let mut y = 0;
    let mut g = 0;
    let mut b = 0;
    let mut v = 0;
    for char in program.chars() {
        match char {
            'r' => r += 1,
            'o' => o += 1,
            'y' => y += 1,
            'g' => g += 1,
            'b' => b += 1,
            'v' => v += 1,
            _ => return Err(format!("Unknown program instruction: {char:?}").into()),
        };
    }

    let program = format!(
        "{}{}{}{}{}{}",
        "r".repeat(r),
        "v".repeat(v),
        "b".repeat(b),
        "g".repeat(g),
        "y".repeat(y),
        "o".repeat(o),
    );

    let total_distance = total_distance(&program)?;
    println!("Total Distance: {total_distance}");

    Ok(())
}
