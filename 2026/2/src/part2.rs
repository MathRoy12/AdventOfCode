use crate::enums::Waypoint;
use std::fs;

pub fn res() -> u32 {
    let content = fs::read_to_string("input.txt").unwrap();

    // Count how many of each instruction we have
    let mut counts = [0u32; 6];
    for char in content.chars() {
        if let Some(wp) = Waypoint::from_char(char) {
            counts[wp as usize] += 1;
        }
    }

    let mut current = Waypoint::Red as u32;
    let mut dist: u32 = 0;
    let mut remaining = counts.iter().sum::<u32>();

    while remaining > 0 {
        // Try distances from 6 (furthest) down to 1
        for step in (1..=6).rev() {
            let next = (current + step) % 6;
            if counts[next as usize] > 0 {
                counts[next as usize] -= 1;
                remaining -= 1;
                dist += step;
                current = next;
                break;
            }
        }
    }

    dist
}
