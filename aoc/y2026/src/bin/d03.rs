use y2026::{multiplex_task, verboseln};

fn main() {
    multiplex_task(be_there, be_square, "d03_1.txt", "d03_1.txt");
}

fn setup_board(input: &str) -> (usize, usize, Vec<u8>) {
    let width = str::len(input.lines().next().unwrap());
    let height = input.lines().count();
    let flat_board: Vec<u8> = input
        .chars()
        .filter_map(|c| match c {
            '#' => Some(1), // Tree
            '.' => Some(0), // No tree
            _ => None,      // Newline
        })
        .collect();
    debug_assert!(flat_board.len() == width * height);
    (width, height, flat_board)
}

fn be_there(input: &str) -> i64 {
    let (width, height, flat_board) = setup_board(input);
    let board = |row: usize, col: usize| -> u8 { flat_board[row * width + col] };

    let mut result: i64 = 0;
    for row in 0..height - 1 {
        for col in 0..width - 1 {
            if board(row, col) == 0 {
                continue;
            }
            for i in 1..(height - row).min(width - col) {
                if board(row + i, col) == 1
                    && board(row, col + i) == 1
                    && board(row + i, col + i) == 1
                {
                    verboseln!("Found square: ({col}, {row}) -- ({}, {})", col + i, row + i);
                    result += 1;
                }
            }
        }
    }
    result
}

fn be_square(input: &str) -> i64 {
    let (width, height, flat_board) = setup_board(input);
    let width = width as i64;
    let height = height as i64;
    let board = |row: i64, col: i64| -> u8 {
        if row < 0 || row >= height || col < 0 || col >= width {
            return 0; // hacky but cannot be bothered rn
        }
        flat_board[(row * width as i64 + col) as usize]
    };

    // Iterate over trees:
    let mut result: i64 = 0;
    for row in 0..height - 1 {
        for col in 0..width - 1 {
            if board(row, col) == 0 {
                continue;
            }
            let max_down = col.min(height - row);
            for i in 1..(height - row).min(width - col) {
                for offset in 0..=max_down {
                    // Clockwise:
                    if board(row + offset, col + i) == 1
                        && board(row + i, col - offset) == 1
                        && board(row + i + offset, col + i - offset) == 1
                    {
                        verboseln!("Found square: ({col}, {row}) -- ({}, {})", col + i, row + i);
                        result += 1;
                    }
                }
            }
        }
    }
    result
}

// -------- Test Cases ------------------
#[cfg(test)]
mod test {
    use crate::{be_square, be_there};

    #[test]
    fn test_1() {
        assert_eq!(be_there("#...#\n.....\n.....\n.....\n#...#"), 1);
        assert_eq!(be_there(".#..#\n.....\n.....\n.#..#\n....."), 1);
        assert_eq!(be_there(".....\n.....\n.##..\n.##..\n.....\n"), 1);
        assert_eq!(be_there("#.###\n.##.#\n##.##\n.#.#.\n.##.#\n"), 1);
        assert_eq!(be_there("#..#\n.##.\n.##.\n#..#\n"), 2);
        assert_eq!(be_there("#...#\n.....\n..#.#\n.....\n#.#.#"), 2);
        assert_eq!(
            be_there("#...#..\n.......\n..#...#\n.......\n#...#..\n.......\n..#...#\n"),
            2
        );
        assert_eq!(be_there(".##..\n.##.#\n.....\n#.##.\n..##.\n"), 2);
        assert_eq!(be_there("#.#.#\n.....\n#.#.#\n.....\n#.#.#\n"), 5);
        assert_eq!(be_there("#####\n#####\n#####\n#####\n#####\n"), 30);
    }

    #[test]
    fn test_2() {
        assert_eq!(be_square("#...#\n.....\n.....\n.....\n#...#"), 1);
        assert_eq!(be_square(".#...\n....#\n.....\n#....\n...#.\n"), 1);
        assert_eq!(be_square("...#.\n#....\n.....\n....#\n.#...\n"), 1);
        assert_eq!(
            be_square("#..#..#\n.......\n.......\n#..#..#\n.......\n.......\n#..#..#\n"),
            6
        );
        assert_eq!(
            be_square("..#....\n....#..\n.#....#\n...#...\n#....#.\n..#....\n....#..\n"),
            6
        );
        assert_eq!(be_square("#.###\n.##.#\n##.##\n.#.#.\n.##.#\n"), 5);
        assert_eq!(
            be_square("#######\n#######\n#######\n#######\n#######\n#######\n#######\n"),
            196
        );
    }
}
