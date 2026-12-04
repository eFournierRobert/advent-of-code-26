use std::{fs::read_to_string, io};

fn main() -> io::Result<()>{
    let mut forrest = [['0'; 141]; 141];

    for (i, line) in read_to_string("input.txt")?.lines().enumerate() {
        for (j, c) in line.chars().enumerate() {
            forrest[i][j] = c;
        }
    }

    let part_1 = part_1(forrest);
    let part_2 = part_2(forrest);
    println!("Part 1 counted {} squares", part_1);
    println!("Part 2 counted {} squares", part_2);

    Ok(())
}

fn part_2(forrest: [[char; 141]; 141]) -> i32 {
    let mut squares_counter = 0;
    let mut row_trees = Vec::new();
    for (i, row) in forrest.iter().enumerate() {
        for (j, col) in row.iter().enumerate() {
            if col == &'.' {
                continue;
            }

            for (tree_i, tree_j) in &row_trees {
                if &j <= tree_j {
                    continue;
                }

                let dif_i = i - tree_i;
                let dif_j = j - tree_j;

                let left_i = i + dif_j;
                let left_j = j.checked_sub(dif_i);

                let right_i = tree_i + dif_j;
                let right_j = tree_j.checked_sub(dif_i);

                if left_i >= forrest.len() || left_j.is_none() || right_i >= forrest.len() || right_j.is_none(){
                    continue;
                }

                if forrest[left_i][left_j.unwrap()] == '#' && forrest[right_i][right_j.unwrap()] == '#' {
                    squares_counter += 1;
                }
            }
            
            row_trees.push((i, j));
        }
    }

    squares_counter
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