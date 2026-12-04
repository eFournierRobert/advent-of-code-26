use std::{fs::read_to_string, io};

fn main() -> io::Result<()>{
    let mut forrest = [['0'; 141]; 141];

    for (i, line) in read_to_string("input.txt")?.lines().enumerate() {
        for (j, c) in line.chars().enumerate() {
            forrest[i][j] = c;
        }
    }

    println!("Counted {} squares", part_1(forrest));

    Ok(())
}

fn part_1(forrest: [[char; 141]; 141]) -> i32 {
    let mut squares_counter = 0;
    let mut row_trees = Vec::new();
    for (i, row) in forrest.iter().enumerate() {
        for (j, col) in row.iter().enumerate() {
            if col == &'.' {
                continue;
            }

            for tree_index in &row_trees {
                let square_len = j - tree_index;

                let next_i = i + square_len;
                let next_second_j = j.checked_sub(square_len);
                if next_i >= forrest.len() || next_second_j.is_none() {
                    continue;
                }

                if forrest[next_i][j] == '#' && forrest[next_i][next_second_j.unwrap()] == '#' {
                    squares_counter += 1;
                }
            }
            
            row_trees.push(j);
        }

        row_trees.clear();
    }

    squares_counter
}