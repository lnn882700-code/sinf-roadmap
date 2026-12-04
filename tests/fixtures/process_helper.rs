// Does nothing and just exits after waiting for 30 seconds.

use std::process::{Child, Command};

fn spawn_child(program: &str, args: &[String]) -> Child {
    Command::new(program)
        .args(args)
        .spawn()
        .expect("failed to run command")
}

fn main() {
    let mut args: Vec<String> = std::env::args().collect();
    let program = args.remove(0);
    let spawn = args.last().is_some_and(|last| last == "1");
    let child = spawn.then(|| {
        args.pop();
        spawn_child(&program, &args)
    });
    let seconds = if child.is_some() { 3 } else { 30 };
    std::thread::sleep(std::time::Duration::from_secs(seconds));
}
