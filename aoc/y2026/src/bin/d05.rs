use y2026::multiplex_task;

fn main() {
    multiplex_task(michael_wave, push_harder, "d05_1.txt", "d05_1.txt");
}

#[derive(Debug)]
enum Button {APP(usize), MUL(usize), DIV(usize), REP(usize, usize), OCT, BCK}

impl Button {
    fn press(&self, val: usize) -> usize {
        match self {
            Button::APP(num) => val * 10 + num,
            Button::MUL(num) => val * num,
            Button::DIV(num) => val / num,
            Button::REP(before, after) => {
                if val == 0 && *before == 0 {
                    return *after;
                }
                let [mut n, mut result, mut mult]: [usize; 3] = [val, 0, 1];
                while n > 0 {
                    let digit = n % 10;
                    result += (if digit == *before { *after } else { digit }) * mult;
                    n /= 10;
                    mult *= 10;
                }
                result
            }
            Button::OCT => {
                let [mut n, mut result, mut mult]: [usize; 3] = [val, 0, 1];
                while n > 0 {
                    let digit = n % 8;
                    result += digit * mult;
                    n /= 8;
                    mult *= 10;
                }
                result
            }
            Button::BCK => val / 10,
        }
    }
}

fn parse(input: &str) ->Vec<Button> {
    let b2u = |digit: &u8| (digit - b'0') as usize;
    input .split("[")
        .filter_map(|substr| {
            if substr.is_empty() { return None; }
            Some(match substr.trim().as_bytes().split_last().unwrap().1 {
                [before @ b'0'..=b'9', b'-', b'>', after @ b'0'..=b'9'] =>  Button::REP(b2u(before), b2u(after)),
                [digit @ b'0'..=b'9'] => Button::APP((digit - b'0') as usize),
                [b'*', rest @ ..] => Button::MUL((rest[0] - b'0') as usize),
                [b'/', rest @ ..] => Button::DIV((rest[0] - b'0') as usize),
                [b'o', b'c', b't'] => Button::OCT,
                [b'b', b'k', b's', b'p'] => Button::BCK,
                _ => panic!("Invalid input: {:?}", substr.as_bytes().split_last().unwrap().1),
            })
        }).collect()
}

fn count(cache: &[u8]) -> i64 {
    let mut result = 0;
    for (i, val) in cache.iter().enumerate() {
        if *val < u8::MAX { result += i; }
    }
    result as i64
}

fn michael_wave(input: &str) -> i64 {
    let mut cache = [u8::MAX;1000]; // Stores smallest depth for each number
    cache[0] = 0;
    backtrack(0, 1, 3, &parse(input), &mut cache);
    count(&cache)
}

fn push_harder(input: &str) -> i64 {
    let mut cache = [u8::MAX;10000]; // Stores smallest depth for each number
    cache[0] = 0;
    backtrack(0, 1, u8::MAX, &parse(input), &mut cache);
    count(&cache)
}

// Actually, I believe BFS would be faster here. But DFS is nicer to look at :)
fn backtrack(val: usize, depth: u8, max_depth: u8, inputs: &Vec<Button>, cache: &mut [u8]) {
    if depth > max_depth { return; }
    for button in inputs {
        let new_val = button.press(val);
        if new_val > 9999 { continue; }
        if depth < cache[new_val] {
            cache[new_val] = depth;
            backtrack(new_val, depth + 1, max_depth, inputs, cache);
        }
    }
}

#[cfg(test)]
mod test {
    use crate::{Button, michael_wave, push_harder};

    #[test]
    fn test_functions() {
        let app = Button::APP(5);
        assert_eq!(app.press(2), 25);
        assert_eq!(app.press(0), 5);
        let app = Button::MUL(9);
        assert_eq!(app.press(9), 81);
        assert_eq!(app.press(0), 0);
        let app = Button::DIV(9);
        assert_eq!(app.press(80), 8);
        assert_eq!(app.press(0), 0);
        let app = Button::REP(3, 9);
        assert_eq!(app.press(1337), 1997);
        assert_eq!(app.press(3003), 9009);
        let app = Button::REP(0, 9);
        assert_eq!(app.press(0), 9);
        assert_eq!(Button::OCT.press(123), 173);
        assert_eq!(Button::OCT.press(173), 255);
    }

    #[test]
    fn test_task1() {
        assert_eq!(michael_wave("[9] [*9] [/2] [1->9] [oct] [bksp]"), 4268);
    }

    #[test]
    fn test_task2() {
        assert_eq!(push_harder("[9] [*9] [/2] [1->9] [oct] [bksp]"), 35332647);
    }
}
