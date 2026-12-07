use y2026::{multiplex_task, verboseln};

fn main() {
    multiplex_task(
        |input| input.lines().map(shortest_sequence).sum::<i64>(),
        |input| shortest_sequence(input.lines().collect::<String>().as_str()),
        "d04_1.txt",
        "d04_1.txt",
    );
}

fn check_and_populate(pattern: &mut [u8], substring: &[u8]) -> bool {
    for (c, o) in pattern.iter_mut().zip(substring) {
        if *c == b'?'  {
            if *o != b'?' {
                *c = *o // forced to populate '?'
            }
        } else if *c != *o && *o != b'?' {
            return false;
        }
    }
    true
}

fn shortest_sequence(line: &str) -> i64 {
    // Find shortest span
    let first_idx = line.find(|c| c != '?').unwrap_or(usize::MAX);
    if first_idx == usize::MAX {
        return 1; // Only question marks
    }
    let last_idx = line.rfind(|c| c != '?').unwrap();
    let slice = &line.as_bytes()[first_idx..=last_idx];
    verboseln!( "{}\nRange of interest: ({:?}), ", line, str::from_utf8(slice));
    // See if it contains duplicates
    for pattern_len in 1..slice.len() {
        // try all possible patterns
        let pattern = Vec::from(&slice[0..pattern_len]);
        // Slide pattern across slice with offset:
        'inner: for offset in 0..pattern_len {
            let mut working_pattern = pattern.clone();
            // Sliding window
            let mut idx = offset;
            if !check_and_populate(&mut working_pattern[pattern_len - idx..], &slice) {
                continue;
            }
            while idx < slice.len() {
                if !check_and_populate(&mut working_pattern, &slice[idx..slice.len().min(idx+pattern_len)]) {
                    continue 'inner;
                }
                idx += pattern_len;
            }
            verboseln!("Found pattern: {:?}", str::from_utf8(&working_pattern));
            return pattern_len as i64;
        }
    }
    verboseln!("Found no pattern. Using full range");
    return slice.len() as i64;
}

#[cfg(test)]
mod test {
    use crate::shortest_sequence;

    #[test]
    fn test_1() {
        assert_eq!(shortest_sequence("rgbrgbrgbr"), 3);
        assert_eq!(shortest_sequence("?rv"), 2);
        assert_eq!(shortest_sequence("o??v???y"), 5);
        assert_eq!(shortest_sequence("??bg?v??"), 4);
        assert_eq!(shortest_sequence("??b?????"), 1);
        assert_eq!(shortest_sequence("???"), 1);
        assert_eq!(shortest_sequence("go?b?vg"), 6);
        assert_eq!(shortest_sequence("gg?"), 1);
        assert_eq!(shortest_sequence("?g?"), 1);
        assert_eq!(shortest_sequence("?g"), 1);
        assert_eq!(shortest_sequence("g"), 1);
        assert_eq!(shortest_sequence("g?"), 1);
        assert_eq!(shortest_sequence("b???r??o"), 5);
    }
    #[test]
    fn test_2() {
        assert_eq!(shortest_sequence("rro???g?g?????r???????g???yy?v?o???vb?g???y??v?or????r?o????????r??v?r"), 16);
    }
}
