use y2026::{multiplex_task, verboseln};

fn main() {
    multiplex_task(emergency_shovel, emergency_shovel, "d07_1.txt", "d07_1.txt");
}

#[derive(Debug)]
enum Position {AT, BETWEEN(String, String), FROM(String)}

fn emergency_shovel(input: &str) -> Point {

    let mut map = Tree::default();
    for line in input.lines() {
        let mut words = line.split_ascii_whitespace();
        match (words.next(), words.next(), words.next(), words.next(), words.next(), words.next()) {
            (Some(location), Some("is"), Some("at"), Some(coordinates), None, None) => {
                map.insert(location.as_bytes(), Some(Point::from_word(coordinates)), Position::AT);
            },
            (Some(location), Some("is"), Some("between"), Some(first), Some("and"), Some(second)) => {
                map.insert(location.as_bytes(), None, Position::BETWEEN(first.to_string(), second.to_string()));
            },
            (Some(location), Some("is"), Some(offset), Some("from"), Some(other), None) => {
                map.insert(location.as_bytes(), Some(Point::from_word(offset)), Position::FROM(other.to_string()));
            },
            other => panic!("Invalid input: {:?}", other),
        }
    }
    verboseln!("Shovel is at {:?}", &map.get("SHOVEL".as_bytes()));
    find("SHOVEL", &mut map)
}

fn find(name: &str, map: &mut Tree) -> Point {

    let (point, position) = map.get(name.as_bytes());
    let result = match position {
        Some(Position::AT) => return point.unwrap(),
        Some(Position::BETWEEN(a, b)) => {
            let (a, b) = (a.to_owned(), b.to_owned());
            find(&a, map).between(find(&b, map))
        },
        Some(Position::FROM(a)) => {
            let point = point.unwrap();
            find(&a.to_owned(), map) + point
        },
        None => panic!("Incomplete input"),
    };
    map.insert(name.as_bytes(), Some(result), Position::AT);
    result
}

// --== Test Cases ==--
#[cfg(test)]
mod test {
    use crate::{Point, emergency_shovel};

    const SAMPLE: &str = "A is at 10606,13707
B is +17,-161 from A
C is -91,+60 from D
E is at 10379,13888
G is +0,-0 from H
SHOVEL is between F and C
F is at 9960,13817
D is between E and B";

    #[test]
    fn test_shovel() {
        assert_eq!(emergency_shovel(SAMPLE), Point{x: 10185.0, y: 13797.0})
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
struct Tree {
    position: Option<Position>,
    value: Option<Point>,
    children: [Option<Box<Tree>>; 26],
}

impl Tree {
    fn insert(&mut self, path: &[u8], point: Option<Point>, position: Position) {
        if path.len() == 0 {
            self.value = point;
            self.position = Some(position);
            return;
        }
        let child = self.children[(path[0] - b'A') as usize].get_or_insert_default();
        child.insert(&path[1..], point, position);
    }

    fn get(&self, path: &[u8]) -> (&Option<Point>, &Option<Position>) {
        if path.len() == 0 {
            return (&self.value, &self.position);
        }
        if let Some(child) = &self.children[(path[0] - b'A') as usize] {
            return child.get(&path[1..])
        } else {
            panic!("Tried to get nonexistent child!");
        }
    }
}
