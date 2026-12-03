#[repr(u8)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Waypoint {
    Red = 0,
    Orange = 1,
    Yellow = 2,
    Green = 3,
    Blue = 4,
    Violet = 5,
}

impl Waypoint {
    #[inline]
    pub fn dist_to(self, next: Waypoint) -> u32 {
        let u_next = next as u32;
        let u_self = self as u32;

        if u_next > u_self {
            u_next - u_self
        } else {
            6 + u_next - u_self
        }
    }

    #[inline]
    pub fn from_char(c: char) -> Option<Waypoint> {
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
