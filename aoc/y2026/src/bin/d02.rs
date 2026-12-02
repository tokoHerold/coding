use y2026::*;

fn main() {
    multiplex_task(
        distance_accumulator,
        distance_accumulator,
        "d02_1.txt",
        "d02_2.txt",
    );
}

const LANDMARK_DISTANCES: [[i64; 6]; 6] = [
    //r,o, y, g, b, v  <- destination
    [6, 1, 2, 3, 4, 5], // start: r
    [5, 6, 1, 2, 3, 4], // o
    [4, 5, 6, 1, 2, 3], // y
    [3, 4, 5, 6, 1, 2], // g
    [2, 3, 4, 5, 6, 1], // b
    [1, 2, 3, 4, 5, 6], // v
];

fn get_idx(c: char) -> usize {
    match c {
        'r' => 0,
        'o' => 1,
        'y' => 2,
        'g' => 3,
        'b' => 4,
        'v' => 5,
        _ => panic!("Unrecognized char: {}", c),
    }
}

fn distance_accumulator(input: &str) -> i64 {
    let mut state: char = 'r';
    let mut distance: i64 = 0;
    for next in input.trim().chars() {
        distance += LANDMARK_DISTANCES[get_idx(state)][get_idx(next)];
        state = next;
    }
    distance
}

// ----------- Test cases ---------------
#[cfg(test)]
mod tests {
    use crate::distance_accumulator;

    #[test]
    fn test_examples_first_task() {
        assert_eq!(distance_accumulator("roygbv"), 11);
        assert_eq!(distance_accumulator("vbgyor"), 30);
        assert_eq!(distance_accumulator("vvvvvv"), 35);
    }
}
