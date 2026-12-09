use std::{fs::read_to_string, io};

fn main() -> io::Result<()> {
    let file_content = read_to_string("input.txt")?;


    println!("Part 1 number of instructions: {}", part_1(&file_content));
    Ok(())
}

fn part_1(content: &str) -> usize {
    let mut instructions_counter = 0;

    for line in content.lines() {
        if line == "?".repeat(line.len()) {
            instructions_counter += 1;
            continue;
        }

        let mut all_colors = Vec::new();
        for c in line.chars() {
            if c != '?' && !all_colors.contains(&c){
                all_colors.push(c);
            }
        }

        instructions_counter += replacer(line, &all_colors);
    }

    instructions_counter
}

fn replacer(line: &str, all_colors: &Vec<char>) -> usize {
    if !line.contains('?') {
        let mut pattern: Vec<char> = Vec::new();
        let mut matches = false;

        for c in line.chars() {
            pattern.push(c);

            let mut seq = String::new();
            for i in 0..line.len() {
                seq.push(pattern[i % pattern.len()]);
            }

            if seq == line {
                matches = true;
                break;
            }
        }

        return if matches { pattern.len() } else { usize::MAX };
    }

    let mut instructions_counter = usize::MAX;
    for (i, c) in line.chars().enumerate() {
        if c == '?' {
            for color in all_colors.iter() {
                let mut s = String::from(line);
                s.replace_range(i..i+1, &color.to_string());
                let inst = replacer(&s, all_colors);
                if inst < instructions_counter {
                    instructions_counter = inst;
                }
            }
        }
    }

    instructions_counter
}
