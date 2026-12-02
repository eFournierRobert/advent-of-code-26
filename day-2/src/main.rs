use std::{fs, io};

fn main() -> io::Result<()>{
    let program = fs::read_to_string("input.txt")?;
    
    println!("Part 1 distance travelled: {}", dist_calculator(program));
    Ok(())
}

fn dist_calculator(program: String) -> i32 {
    let waypoints = ['r', 'o', 'y', 'g', 'b', 'v'];

    let mut dynamic_programming = [[0; 26]; 6];

    let mut dist_traveled = 0;
    let mut current_p = 0;

    for next_waypoint in program.trim().chars() {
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
