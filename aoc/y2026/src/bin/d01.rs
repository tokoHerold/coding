
use y2026::{ScopedTimer, read_file};

fn main() {
    let content = read_file("test.txt");
    let _timer = ScopedTimer::new("Day 01");
    let mut sum: u64 = 0;
    for i in 0..123456789 {
        sum += i;
    }
    println!("Content: {}, sum={}", content, sum);
}
