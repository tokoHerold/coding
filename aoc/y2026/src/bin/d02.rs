use y2026::*;

fn main() {
    multiplex_task(
        distance_accumulator,
        distance_maxing,
        "d02_1.txt",
        "d02_1.txt",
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

fn distance_maxing(input: &str) -> i64 {
    let mut counts = [0i64; 6];
    for c in input.trim().chars() {
        counts[get_idx(c)] += 1;
    }
    verboseln!("{:?}", counts);
    let mut distance: i64 = 0;
    // Add repetitions
    for count in counts {
        if count > 0 {
            distance += (count - 1) * 6;
        }
    }
    if counts[0] > 0 {
        distance += 6; // edge case: start with red
    }
    verboseln!("Distance w/o transitions: {}", distance);
    // Add state transitions
    // Optimal order: r, v, b, g, y, o
    let [mut state, mut next_state]: [i64; 2] = [0, 5];
    'outer: while next_state > 0 {
        dbg!(next_state);
        while counts[next_state as usize] <= 0 {
            next_state -= 1; // skip non-existing landmarks
            if next_state <= 0 {
                break 'outer;
            }
        }
        distance += LANDMARK_DISTANCES[state as usize][next_state as usize];
        verboseln!( "State transition: {} -> {}; new distance: {}", state, next_state, distance);
        state = next_state;
        next_state -= 1;
    }
    distance
}

// ----------- Test cases ---------------
#[cfg(test)]
mod tests {
    use crate::{distance_accumulator, distance_maxing};

    #[test]
    fn test_examples_first_task() {
        assert_eq!(distance_accumulator("roygbv"), 11);
        assert_eq!(distance_accumulator("vbgyor"), 30);
        assert_eq!(distance_accumulator("vvvvvv"), 35);
    }

    #[test]
    fn test_examples_second_task() {
        assert_eq!(distance_maxing("rybryb"), 32);
        assert_eq!(distance_maxing("vrvbvg"), 33);
        assert_eq!(distance_maxing("groovyyoyo"), 55);
        assert_eq!(distance_maxing("roygbvroygbvroygbv"), 103);
    }
}
