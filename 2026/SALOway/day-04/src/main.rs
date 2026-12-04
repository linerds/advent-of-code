use std::error::Error;
use std::fs::read_to_string;
use std::vec;

const DEBUG: bool = false;
const MIN_BLOCK_SIZE: usize = 1;

fn main() -> Result<(), Box<dyn Error>> {
    let path = "input.txt";
    let input = read_lines(path);

    let mut merged_input = vec![];

    for line in input.iter() {
        merged_input.extend(line.chars());
    }
    let minimal_block_size = find_minimal_block_size(&merged_input)?;

    println!("Total instructions: {minimal_block_size}");

    Ok(())
}

fn find_minimal_block_size(line: &Vec<char>) -> Result<usize, Box<dyn Error>> {
    let mut minimal_block_size = MIN_BLOCK_SIZE;
    // Check all possible block sizes
    for block_size in MIN_BLOCK_SIZE..(line.len() + 1) {
        minimal_block_size = block_size;

        // If it was possible to match patterns, you found the minimal size.
        if block_size_is_minimal(block_size, line)? {
            break;
        }
    }
    Ok(minimal_block_size)
}

fn block_size_is_minimal(block_size: usize, line: &Vec<char>) -> Result<bool, Box<dyn Error>> {
    let reminder = line.len() / block_size;
    let line_length = if reminder == 0 {
        line.len()
    } else {
        (reminder + 1) * block_size
    };
    let block_count = line_length / block_size;

    if DEBUG {
        println!(
            "SIZE {block_size} COUNT {block_count} = {} / SIZE | REM ({reminder})",
            line.len()
        );
    }

    let mut previous_block_mask = vec![];

    for current_block_idx in 0..block_count {
        let start = current_block_idx * block_size;
        let end = block_size;
        let block = to_block(&line, start, end, block_size);
        let block_mask = to_block_mask(&block)?;

        if DEBUG {
            for mask in block_mask.iter() {
                print!("{:#08b}  ", mask);
            }
            print!(": Block {:?}  ", block);
            print!("\n");
        }

        if previous_block_mask.is_empty() {
            previous_block_mask = block_mask;
            continue;
        }

        if DEBUG {
            for mask in previous_block_mask.iter() {
                print!("{:#08b}  ", mask);
            }
            print!(": Previous Mask",);
            print!("\n");
        }

        for idx in 0..previous_block_mask.len() {
            let prev_mask = previous_block_mask[idx];
            let new_mask = block_mask[idx];

            if DEBUG {
                println!("Prev {idx}:   {:#08b}  ", previous_block_mask[idx]);
                println!("Applying: {:#08b}  ", new_mask);
            }

            if (new_mask & prev_mask) == 0 {
                // If they don't equal, it means that we cannot use the block of this
                // size and should try the next one.
                if DEBUG {
                    println!("^^ I don't like it ^^");
                }
                return Ok(false);
            }

            // Ensure that '?' is replaced with fine data.
            if new_mask != 0b111111 {
                previous_block_mask[idx] = new_mask;
            }

            if DEBUG {
                println!("New:      {:#08b}  ", previous_block_mask[idx]);
            }
        }
    }
    Ok(true)
}

fn find_total(input: &Vec<String>) -> Result<usize, Box<dyn Error>> {
    let mut total = 0;
    for line in input.iter() {
        println!("Line: {line}");
        let chars = line.chars().collect();
        let minimal_block_size = find_minimal_block_size(&chars)?;
        println!("Instructions: {minimal_block_size}");
        total += minimal_block_size;
    }
    Ok(total)
}

fn to_block(line: &Vec<char>, start: usize, take: usize, block_size: usize) -> Vec<char> {
    let mut block: Vec<char> = line.iter().copied().skip(start).take(take).collect();
    while block.len() < block_size {
        block.push('?');
    }
    block
}

fn to_block_mask(block: &Vec<char>) -> Result<Vec<usize>, Box<dyn Error>> {
    let mut block_mask = vec![];
    for character in block.iter() {
        let char_mask = to_char_mask(&character)?;
        block_mask.push(char_mask);
    }

    Ok(block_mask)
}

fn to_char_mask(character: &char) -> Result<usize, Box<dyn Error>> {
    let id = match character {
        '?' => 0b111111,
        'r' => 0b000001,
        'o' => 0b000010,
        'y' => 0b000100,
        'g' => 0b001000,
        'b' => 0b010000,
        'v' => 0b100000,
        _ => panic!("Baka"),
    };
    Ok(id)
}

fn read_lines(filename: &str) -> Vec<String> {
    let mut result = Vec::new();

    for line in read_to_string(filename).unwrap().lines() {
        result.push(line.to_string())
    }

    result
}
