use std::{
    cmp::Reverse, collections::BinaryHeap, fs::File, io::{self, BufRead, BufReader},
};

struct Crate {
    id: String,
    count: u32,
}

impl Ord for Crate {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        self.count.cmp(&other.count)
    }
}

impl PartialOrd for Crate {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

impl PartialEq for Crate {
    fn eq(&self, other: &Self) -> bool {
        self.count == other.count
    }
}

impl Eq for Crate {}

fn main() -> io::Result<()> {
    let is_part_2 = true;

    let f = File::open("input.txt")?;
    let reader = BufReader::new(f);

    let answer = if is_part_2 { part2(reader) } else { part1(reader) };

    println!("Answer is {}", answer);

    Ok(())
}

fn part2(reader: BufReader<File>) -> u32 {
    let mut appearances: BinaryHeap<Reverse<Crate>> = BinaryHeap::new();

    for line_result in reader.lines() {
        let line = line_result.unwrap();

        let mut all_elements = Vec::new();
        let mut found = false;
        while !appearances.is_empty() {
            let mut current_crate = appearances.pop().unwrap().0;
            if current_crate.id == line {
                current_crate.count += 1;
                appearances.push(Reverse(current_crate));

                found = true;
                break;
            } else {
                all_elements.push(current_crate);
            }
        }

        if !found {
            appearances.push(Reverse(Crate { id: line, count: 1 }));
        }

        for elem in all_elements {
            appearances.push(Reverse(elem));
        }
    }

    let first_id: u32 = appearances.pop().unwrap().0.id.trim().parse().unwrap();
    let second_id: u32 = appearances.pop().unwrap().0.id.trim().parse().unwrap();
    let third_id: u32 = appearances.pop().unwrap().0.id.trim().parse().unwrap();

    return first_id * second_id * third_id;
}

fn part1(reader: BufReader<File>) -> u32 {
    let mut appearances: BinaryHeap<Crate> = BinaryHeap::new();

    for line_result in reader.lines() {
        let line = line_result.unwrap();

        let mut all_elements = Vec::new();
        let mut found = false;
        while !appearances.is_empty() {
            let mut current_crate = appearances.pop().unwrap();
            if current_crate.id == line {
                current_crate.count += 1;
                appearances.push(current_crate);

                found = true;
                break;
            } else {
                all_elements.push(current_crate);
            }
        }

        if !found {
            appearances.push(Crate { id: line, count: 1 });
        }

        for elem in all_elements {
            appearances.push(elem);
        }
    }

    let first_id: u32 = appearances.pop().unwrap().id.trim().parse().unwrap();
    let second_id: u32 = appearances.pop().unwrap().id.trim().parse().unwrap();
    let third_id: u32 = appearances.pop().unwrap().id.trim().parse().unwrap();

    return first_id * second_id * third_id;
}
