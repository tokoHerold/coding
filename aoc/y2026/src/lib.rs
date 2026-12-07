use std::{env, fs, path::Path, time::Instant};

/// Reads the contents of an input file under data/ file into a String.
fn read_file(path: &str) -> String {
    let fs_path = Path::new("data").join(path);
    fs::read_to_string(fs_path).expect("Failed to read file!")
}

/// Determines whether or not to run the first or second task, via commandline args.
/// If no argument is passed, defaults to first task (true).
/// Only if a 2 is passed as the first command line argument, this function becomes false.
fn is_first_task() -> bool {
    let first_arg = env::args().nth(1).unwrap_or("1".to_string());
    match first_arg.as_str() {
        "1" => println!("Running first subtask."),
        "2" => println!("Running second subtask."),
        _ => panic!("Unrecognized argument! Use '1' or '2' to specify the subtask"),
    }
    first_arg == "1"
}

/// Helper function that can be called to automatically read an input and invoke the task-specific
/// function. 
///
/// # Arguments
/// - first_task: Task-1 function-pointer. Called when no command-line argument or '1' is passed.
/// - second_task: Task-2 function-pointer. Called, when '2' is passed as a command line argument.
/// - first_path: Path to the first input file, relative to data/
/// - first_path: Path to the second input file, relative to data/
pub fn multiplex_task<T: std::fmt::Display, S: std::fmt::Display>(
    first_task: impl Fn(&str) -> T,
    second_task: impl Fn(&str) -> S,
    first_path: &str,
    second_path: &str,
) {
    if is_first_task() {
        let input = read_file(first_path);
        let result = {
            let _timer = ScopedTimer::new("Timer");
            first_task(input.as_str())
        };
        println!("Result: {}", result);
    } else {
        let input = read_file(second_path);
        let result = {
            let _timer = ScopedTimer::new("Timer");
            second_task(input.as_str())
        };
        println!("Result: {}", result);
    }
}

/// A RAII timer implementation, that starts measuring as soon as it is constructed, and writes the
/// duration to stdout once it drops out of scope.
struct ScopedTimer<'a> {
    label: &'a str,
    start: Instant,
}

impl<'a> ScopedTimer<'a> {
    pub fn new(label: &'a str) -> Self {
        Self {
            label,
            start: Instant::now(),
        }
    }
}

impl Drop for ScopedTimer<'_> {
    fn drop(&mut self) {
        println!("[{}] Time: {:.3?}", self.label, self.start.elapsed());
    }
}

#[macro_export]
macro_rules! verboseln {
    ($($arg:tt)*) => {
        if cfg!(any(debug_assertions, feature = "verbose")) {
            println!("(V) {}", format_args!($($arg)*));
        }
    };
}

#[macro_export]
macro_rules! verbose {
    ($($arg:tt)*) => {
        if cfg!(any(debug_assertions, feature = "verbose")) {
            print!("(V) {}", format_args!($($arg)*));
        }
    };
}
