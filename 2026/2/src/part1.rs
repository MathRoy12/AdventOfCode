use crate::enums::Waypoint;
use std::fs;

pub fn res() -> u32 {
    let content = fs::read_to_string("input.txt").unwrap();

    let mut current_state = Waypoint::Red;
    let mut dist: u32 = 0;
    for char in content.chars() {
        let next = Waypoint::from_char(char);
        if next == None {
            continue;
        }
        dist += current_state.dist_to(next.unwrap());
        current_state = next.unwrap();
    }

    dist
}
