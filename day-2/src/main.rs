use std::{cmp::Ordering, fs, io};

fn main() -> io::Result<()>{
    let program = fs::read_to_string("input.txt")?;
    
    part1(&program);
    part2(&program);
    
    Ok(())
}

fn part2(program: &String) {
    let mut program_chars: Vec<char> = program.chars().collect();
    program_chars.sort_by(|a, b| {
        if a == b {
            return Ordering::Equal;
        }

        let ordering = ['r', 'v', 'b', 'g', 'y', 'o'];
        let mut position_a = 0;
        let mut position_b = 0;
        for (i, c) in ordering.iter().enumerate() {
            if a == c {
                position_a = i;
            } else if b == c {
                position_b = i;
            }
        }

        position_a.cmp(&position_b)
    });

    let sorted_program = program_chars.iter().collect::<String>();

    println!("Part 2 distance travelled: {}", dist_calculator(&sorted_program));
}


fn part1(program: &String) {
    println!("Part 1 distance travelled: {}", dist_calculator(&program));
}

fn dist_calculator(program: &String) -> i32 {
    let waypoints = ['r', 'o', 'y', 'g', 'b', 'v'];

    let mut dynamic_programming = [[0; 26]; 6];

    let mut dist_traveled = 0;
    let mut current_p = 0;

    for next_waypoint in program.trim().chars() {
        if next_waypoint == '\n' {
            continue;
        }

        let original_dist = dist_traveled;

        current_p = (current_p + 1) % 6;
        dist_traveled += 1;

        if next_waypoint == waypoints[current_p] {
            continue;
        }

        let next_waypoint_p = next_waypoint as usize - 'a' as usize;

        if dynamic_programming[current_p][next_waypoint_p] != 0 {
            dist_traveled += dynamic_programming[current_p][next_waypoint_p];
            continue;
        }
        
        while next_waypoint != waypoints[current_p] {
            current_p = (current_p + 1) % 6;
            dist_traveled += 1;
        }

        dynamic_programming[current_p][next_waypoint_p] = dist_traveled - original_dist;
    }

    return dist_traveled;
}
