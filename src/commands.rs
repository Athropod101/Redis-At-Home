use super::resp::*;

pub fn execute_command(cmd: Commands) -> String {
    match cmd.list[0].to_uppercase().as_str() {
        "PING" | "ECHO" => callout(cmd),
        _ => package("Error: Unknown command"),
    }
}

fn callout(mut cmd: Commands) -> String {
    let name: &str = &cmd.list[0][..];
    match cmd.len {
        1 => {
            if name.to_uppercase() == "PING" {
                package("PONG")
            } else {
                package("ECHO usage: ECHO <message>")
            }
        }
        2 => package(cmd.list.swap_remove(1).as_str()),
        _ => {
            let mut msg = String::new();
            if name == "PONG" {
                msg.push_str("[message]");
            } else {
                msg.push_str("<message>");
            }
            package(&format!("{} usage: {}", name, msg)[..])
        }
    }
}
