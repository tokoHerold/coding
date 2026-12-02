use y2026::{multiplex_task, verboseln};

fn main() {
    multiplex_task(
        thing_finder,
        uncommon_thing_finder,
        "d01_1.txt",
        "d01_2.txt",
    );
}

fn bucket_store(input: &str) -> [u8; 1000] {
    let mut buckets: [u8; 1000] = [0; 1000];
    for line in input.lines() {
        let value = line.parse::<usize>().unwrap();
        buckets[value] += 1;
    }
    buckets
}

fn thing_finder(input: &str) -> i64 {
    let buckets = bucket_store(input);
    // Find three highest counts by trickling down values
    let [mut highest_idx, mut second_idx, mut third_idx] = [0usize; 3];
    let [mut highest_val, mut second_val, mut third_val] = [0u8; 3];
    for idx in 100..1000 {
        let count = buckets[idx];
        if count > highest_val {
            third_idx = second_idx;
            third_val = second_val;
            second_idx = highest_idx;
            second_val = highest_val;
            highest_idx = idx;
            highest_val = count;
        } else if count > second_val {
            third_idx = second_idx;
            third_val = second_val;
            second_idx = idx;
            second_val = count;
        } else if count > third_val {
            third_idx = idx;
            third_val = count;
        }
    }
    let product = highest_idx as u64 * second_idx as u64 * third_idx as u64;
    verboseln!(
        "Found highest indices {}, {}, {}, product: {}",
        highest_idx, second_idx, third_idx, product
    );
    product as i64
}

fn uncommon_thing_finder(input: &str) -> i64 {
    let buckets = bucket_store(input);
    // Find three highest counts by trickling ~~down~~ up values
    let [mut lowest_idx, mut second_idx, mut third_idx] = [0usize; 3];
    let [mut lowest_val, mut second_val, mut third_val] = [255u8; 3];
    for idx in 100..1000 {
        let count = buckets[idx];
        if count == 0 {
            continue;
        }
        if count < lowest_val {
            third_idx = second_idx;
            third_val = second_val;
            second_idx = lowest_idx;
            second_val = lowest_val;
            lowest_idx = idx;
            lowest_val = count;
        } else if count < second_val {
            third_idx = second_idx;
            third_val = second_val;
            second_idx = idx;
            second_val = count;
        } else if count < third_val {
            third_idx = idx;
            third_val = count;
        }
    }
    let product = lowest_idx as u64 * second_idx as u64 * third_idx as u64;
    verboseln!(
        "Found lowest indices {}, {}, {}, product: {}",
        lowest_idx, second_idx, third_idx, product
    );
    product as i64
}
