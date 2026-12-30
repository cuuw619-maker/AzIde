use std::io::{self, BufRead, Write};

use azide_engine::protocol::handle_command;

fn main() {
    let stdin = io::stdin();
    let stdout = io::stdout();
    let mut handle = stdout.lock();

    for line in stdin.lock().lines() {
        match line {
            Ok(cmd) => {
                let response = handle_command(&cmd);
                if writeln!(handle, "{response}").is_err() || handle.flush().is_err() {
                    break;
                }
            }
            Err(_) => break,
        }
    }
}
