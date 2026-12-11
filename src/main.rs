use std::io::{self, BufRead};

fn main() {
    let tag = "a1a0";
    let stdin = io::stdin();
    for line in stdin.lock().lines().map_while(Result::ok) {
        if line.contains("ms=") {
            println!("[{tag}] {line}");
        }
    }
}
