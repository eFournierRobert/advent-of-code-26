use std::{
    collections::BinaryHeap,
    fs::File,
    io::{self, BufRead, BufReader},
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
    let f = File::open("input.txt")?;
    let reader = BufReader::new(f);

    let mut appearances: BinaryHeap<Crate> = BinaryHeap::new();

    for line_result in reader.lines() {
        let line = line_result?;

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

    println!("Answer is {}", first_id * second_id * third_id);

    Ok(())
}
