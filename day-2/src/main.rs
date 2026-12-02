use std::{fs, io};

fn main() -> io::Result<()> {
    let program = fs::read_to_string("input.txt")?;

    part1(&program);
    part2(&program);

    Ok(())
}

fn part2(program: &str) {
    let ordering = ['r', 'v', 'b', 'g', 'y', 'o'];
    let mut program_chars: Vec<char> = program.trim().chars().collect();
    program_chars.sort_by_key(|k| ordering.iter().position(|c| c == k));

    let sorted_program = program_chars.iter().collect::<String>();

    println!(
        "Part 2 distance travelled: {}",
        dist_calculator(&sorted_program)
    );
}

fn part1(program: &str) {
    println!("Part 1 distance travelled: {}", dist_calculator(program));
}

fn dist_calculator(program: &str) -> i32 {
    let waypoints = ['r', 'o', 'y', 'g', 'b', 'v'];

    let mut dist_traveled = 0;
    let mut current_p: i32 = 0;

    for next_waypoint in program.trim().chars() {
        current_p = (current_p + 1) % 6;
        dist_traveled += 1;

        if next_waypoint == waypoints[current_p as usize] {
            continue;
        }

        let next_waypoint_position = waypoints.iter().position(|&c| c == next_waypoint).unwrap();
        let dist_between = (next_waypoint_position as i32 - current_p).rem_euclid(6);

        dist_traveled += dist_between;
        current_p = (current_p + dist_between) % 6;
    }

    dist_traveled
}
