use y2026::multiplex_task;

fn main() {
    multiplex_task(thing_finder, drop, "d01_1.txt", "d01_2.txt");
}

fn thing_finder(input: String) {
}
