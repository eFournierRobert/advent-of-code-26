use std::{fs::read_to_string, io};

fn main() -> io::Result<()>{
    let mut forest = [['.'; 141]; 141];

    for (i, line) in read_to_string("input.txt")?.lines().enumerate() {
        for (j, c) in line.chars().enumerate() {
            forest[i][j] = c;
        }
    }

    let part_1 = part_1(&forest);
    let part_2 = part_2(&forest);
    println!("Part 1 counted {} squares", part_1);
    println!("Part 2 counted {} squares", part_2);

    Ok(())
}

fn part_2(forest: &[[char; 141]; 141]) -> usize {
    let mut squares_counter = 0;
    let mut previous_trees = Vec::new();
    for (i, row) in forest.iter().enumerate() {
        for (j, col) in row.iter().enumerate() {
            if *col != '#' {
                continue;
            }

            for (tree_i, tree_j) in &previous_trees {
                if &j <= tree_j {
                    continue;
                }

                let dif_i = i - tree_i;
                let dif_j = j - tree_j;

                let left_i = i + dif_j;
                let Some(left_j) = j.checked_sub(dif_i) else {
                    continue;
                };

                let right_i = tree_i + dif_j;
                let Some(right_j) = tree_j.checked_sub(dif_i) else {
                    continue;
                };

                if left_i >= forest.len() || right_i >= forest.len() {
                    continue;
                }

                if forest[left_i][left_j] == '#' && forest[right_i][right_j] == '#' {
                    squares_counter += 1;
                }
            }
            
            previous_trees.push((i, j));
        }
    }

    squares_counter
}

fn part_1(forest: &[[char; 141]; 141]) -> usize {
    let mut squares_counter = 0;
    let mut row_trees = Vec::new();
    for (i, row) in forest.iter().enumerate() {
        for (j, col) in row.iter().enumerate() {
            if *col != '#' {
                continue;
            }

            for tree_index in &row_trees {
                let square_len = j - tree_index;

                let next_i = i + square_len;
                if next_i >= forest.len() {
                    continue;
                }

                if forest[next_i][j] == '#' && forest[next_i][*tree_index] == '#' {
                    squares_counter += 1;
                }
            }
            
            row_trees.push(j);
        }

        row_trees.clear();
    }

    squares_counter
}