use y2026::multiplex_task;

fn main() {
    multiplex_task(
        |input| find("SHOVEL", &mut parse_input(input)).unwrap(),
        where_is_x,
        "d07_1.txt", "d07_1.txt");
}

static mut DISCOVERED_ENTRIES: usize = 0;

#[derive(Debug)]
enum Position {BETWEEN(String, String), FROM(String, Point), ALONG(String, String)}

fn parse_input(input: &str) -> Tree {
    let mut map = Tree::default();
    for line in input.lines() {
        let mut words = line.split_ascii_whitespace();
        match (words.next(), words.next(), words.next(), words.next(), words.next(), words.next()) {
            (Some(location), Some("is"), Some("at"), Some(coordinates), None, None) => {
                map.insert(location.as_bytes(), Some(Point::from_word(coordinates)), None);
            },
            (Some(location), Some("is"), Some("between"), Some(first), Some("and"), Some(second)) => {
                map.insert(location.as_bytes(), None, Some(Position::BETWEEN(first.to_owned(), second.to_owned())));
                map.insert(first.as_bytes(), None, Some(Position::ALONG(second.to_owned(), location.to_owned())));
                map.insert(second.as_bytes(), None, Some(Position::ALONG(first.to_owned(), location.to_owned())));
            },
            (Some(location), Some("is"), Some(offset), Some("from"), Some(other), None) => {
                map.insert(location.as_bytes(), None, Some(Position::FROM(other.to_owned(), Point::from_word(offset))));
                map.insert(other.as_bytes(), None, Some(Position::FROM(location.to_owned(), -Point::from_word(offset))));
            },
            other => panic!("Invalid input: {:?}", other),
        }
    }
    map
}

fn where_is_x(input: &str) -> Point {
    let mut map = parse_input(&input);
    // dbg!(find("SHOVEL", &mut map));
    // dbg!(find("TC", &mut map));
    let res = find("X",  &mut map);
    dbg!(res);
    res.unwrap()
}

fn find(name: &str, map: &mut Tree) -> Option<Point> {
    // dbg!(name);
    let positions = {
        let Some(content) = map.get(name.as_bytes()) else {
            panic!("Could not find {}", name);
        };
        if content.value.is_some() {
            // dbg!(name, content.value);
            return content.value;
        }
        if content.visited {
            return None;
        }
        content.visited = true;
        std::mem::take(&mut content.positions)
    };
    if name == "GDQBB" {
        dbg!(&positions);
    }
    if name == "DCDDN" {
        dbg!(&positions);
    }

    let mut found = None;
    for position in &positions {
        found = match position {
            Position::BETWEEN(a, b) => {
                let (a, b) = (a.to_owned(), b.to_owned());
                if let Some(point_a) = find(&a, map) && let Some(point_b) = find(&b, map) {
                    Some(point_a.between(point_b))
                } else if let Some(point_b) = find(&b, map) && let Some(point_a) = find(&a, map) {
                    Some(point_a.between(point_b))
                } else { None }
            },
            Position::FROM(a, relative) => {
                if let Some(start) = find(&a.to_owned(), map) {
                    Some(start + *relative)
                } else { None }
            },
            Position::ALONG(start, middle) => {
                let (start, middle) = (start.to_owned(), middle.to_owned());
                if let Some(start_point) = find(&start, map) && let Some(mid_point) = find(&middle, map) {
                    let distance = mid_point + -start_point;
                    Some(start_point + distance + distance)
                } else if let Some(mid_point) = find(&middle, map) && let Some(start_point) = find(&start, map)  {
                    let distance = mid_point + -start_point;
                    Some(start_point + distance + distance)
                } else { None }
            }
        };
        if found.is_some() { break; }
    }
    let content = map.get(name.as_bytes()).unwrap();
        content.positions = positions;
    if found.is_some() {
        content.value = found;
        unsafe { DISCOVERED_ENTRIES += 1;
        dbg!(DISCOVERED_ENTRIES); };
    } else {
        // content.visited = false;
    }
    found
}

// --== Test Cases ==--
#[cfg(test)]
mod test {
use crate::{Point, find, parse_input};

    const SAMPLE: &str = "A is at 10606,13707
B is +17,-161 from A
C is -91,+60 from D
E is at 10379,13888
G is +0,-0 from H
SHOVEL is between F and C
F is at 9960,13817
D is between E and B";

    const OTHER: &str = "M is at 5,0
M is between A and B
A is +10,0 from B";

    #[test]
    fn test_shovel() {
        assert_eq!(find("SHOVEL", &mut parse_input(SAMPLE)).unwrap(), Point{x: 10185.0, y: 13797.0});
    }

    #[test]
    fn test_other_way() {
        assert!(find("A", &mut parse_input(OTHER)).is_some());
    }
}

// --== Helper structs ==--

#[derive(Clone, Copy, PartialEq, Debug)]
struct Point {
    x: f64,
    y: f64,
}

impl std::ops::Add for Point {
    type Output = Self;

    fn add(self, rhs: Self) -> Self::Output {
        Point {
            x: self.x + rhs.x,
            y: self.y + rhs.y,
        }
    }
}

impl std::ops::Neg for Point {
    type Output = Self;

    fn neg(self) -> Self::Output {
        Point {
            x: -self.x,
            y: -self.y,
        }
    }
}

impl Point {
    fn from_word(word: &str) -> Self {
        let mut coordinates = word.split(',');
        Point {
            x: coordinates.next().unwrap().parse().unwrap(),
            y: coordinates.next().unwrap().parse().unwrap()
        }
    }

    fn between(&self, other: Self) -> Self {
        Point {
            x: (self.x + other.x) / 2.0,
            y: (self.y + other.y) / 2.0,
        }
    }
}

impl std::fmt::Display for Point {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        writeln!(f, "[{}, {}]", self.x, self.y)
    }
}

#[derive(Default)]
struct Content {
    visited: bool,
    positions: Vec<Position>,
    value: Option<Point>,
}

#[derive(Default)]
struct Tree {
    content: Content,
    children: [Option<Box<Tree>>; 26],
}

impl Tree {
    fn insert(&mut self, path: &[u8], point: Option<Point>, position: Option<Position>) {
        if path.len() == 0 {
            if let Some(_) = point {
                self.content.value = point;
                unsafe { DISCOVERED_ENTRIES += 1 };
            }
            if let Some(pos) = position {
                self.content.positions.push(pos);
            }
            return;
        }
        let child = self.children[(path[0] - b'A') as usize].get_or_insert_default();
        child.insert(&path[1..], point, position);
    }

    fn get(&mut self, path: &[u8]) -> Option<&mut Content> {
        if path.len() == 0 {
            return Some(&mut self.content);
        }
        if let Some(child) = &mut self.children[(path[0] - b'A') as usize] {
            return child.get(&path[1..])
        } else {
            return None;
        }
    }
}
