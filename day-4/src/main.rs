use std::{fs::read_to_string, io};

fn main() -> io::Result<()> {
    let file_content = read_to_string("input.txt")?;


    println!("Part 1 number of instructions: {}", barecode_finder(&file_content));
    println!("Part 2 number of instructions: {}", barecode_finder(&file_content.replace("\n", "")));
    Ok(())
}

fn barecode_finder(content: &str) -> usize {
    let mut instructions_counter = 0;

    for line in content.lines() {
        for length in 1..=line.len() {
            let mut pattern = vec![None; length];
            let mut valid = true;

            for (i, c) in line.chars().enumerate() {
                if c == '?' {
                    continue;
                }

                let slot = i % length;
                match pattern[slot] {
                    None => pattern[slot] = Some(c),
                    Some(x) if x != c => {
                        valid = false;
                        break;
                    }
                    _ => {}
                }
            }

            if valid {
                instructions_counter += pattern.len();
                break;
            }
        }
    }

    instructions_counter
}
