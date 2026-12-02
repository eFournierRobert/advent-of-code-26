use std::{fs, io};

fn main() -> io::Result<()>{
    let program = fs::read_to_string("input.txt")?;
    let waypoints = ['r', 'o', 'y', 'g', 'b', 'v'];

    let mut dist_traveled: u32 = 0;
    let mut current_p = 0;

    for next_waypoint in program.trim().chars() {
        current_p = (current_p + 1) % 6;
        dist_traveled += 1;

        if next_waypoint == waypoints[current_p] {
            continue;
        }

        while next_waypoint != waypoints[current_p] {
            current_p = (current_p + 1) % 6;
            dist_traveled += 1;
        }
    }

    println!("Distance travelled: {}", dist_traveled);
    Ok(())
}
