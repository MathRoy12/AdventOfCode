use std::fs;

#[repr(u8)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Waypoint {
    Red = 0,
    Orange = 1,
    Yellow = 2,
    Green = 3,
    Blue = 4,
    Violet = 5,
}

impl Waypoint {
    #[inline]
    fn dist_to(self, next: Waypoint) -> u32 {
        let u_next = next as u32;
        let u_self = self as u32;

        if u_next > u_self {
            u_next - u_self
        } else {
            6 + u_next - u_self
        }
    }

    #[inline]
    fn from_char(c: char) -> Option<Waypoint> {
        match c {
            'r' => Some(Waypoint::Red),
            'o' => Some(Waypoint::Orange),
            'y' => Some(Waypoint::Yellow),
            'g' => Some(Waypoint::Green),
            'b' => Some(Waypoint::Blue),
            'v' => Some(Waypoint::Violet),
            _ => None,
        }
    }
}

fn main() -> std::io::Result<()> {
    let content = fs::read_to_string("input.txt")?;
    let mut orders = content.chars();

    let mut current_state = Waypoint::from_char(orders.next().unwrap()).unwrap();
    let mut dist: u32 = 0;
    for char in orders {
        let next = Waypoint::from_char(char);
        if next == None {
            continue;
        }
        dist += current_state.dist_to(next.unwrap());
        current_state = next.unwrap();
    }

    println!("{dist}");
    Ok(())
}
