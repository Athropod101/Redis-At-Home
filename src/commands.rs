use super::resp::*;
use super::vault::*;
use std::{collections::HashMap, time::Duration};

const BULK: PKG = PKG::BULK;
const SIMPLE: PKG = PKG::SIMPLE;
const NULL: PKG = PKG::NULL;

pub fn execute_command(cmd: Commands, vault: &mut Vault) -> String {
    match cmd.list[0].to_uppercase().as_str() {
        "PING" | "ECHO" => callout(cmd),
        "SET" => set(cmd, vault),
        "GET" => get(cmd, vault),
        _ => PKG::wrap("Error: Unknown command", PKG::BULK),
    }
}

fn callout(mut cmd: Commands) -> String {
    let name: &str = &cmd.list[0][..];
    match cmd.len {
        1 => {
            if name.to_uppercase() == "PING" {
                PKG::wrap("PONG", SIMPLE)
            } else {
                PKG::wrap("ECHO usage: ECHO <message>", BULK)
            }
        }
        2 => PKG::wrap(cmd.list.swap_remove(1).as_str(), BULK),
        _ => {
            let mut msg = String::new();
            if name == "PONG" {
                msg.push_str("[message]");
            } else {
                msg.push_str("<message>");
            }
            PKG::wrap(&format!("{} usage: {}", name, msg)[..], BULK)
        }
    }
}

fn set(cmd: Commands, vault: &mut Vault) -> String {
    let success: String = PKG::wrap("OK", SIMPLE);
    let failure: String = PKG::wrap(
        "SET usage: SET <key> <value> [EX seconds | PX miliseconds]",
        BULK,
    );

    match cmd.len {
        3 => {
            vault.set(cmd.list[1].to_string(), cmd.list[2].to_string());
            success
        }
        5 => {
            let exp;
            let key = cmd.list[1].to_string();
            let value = cmd.list[2].to_string();
            match cmd.list.last().unwrap().parse::<u64>() {
                Ok(value) => exp = value,
                Err(_) => return failure,
            }

            match &cmd.list[3].to_uppercase()[..] {
                "EX" => {
                    vault.set_exp(key, value, Duration::from_secs(exp));
                    success
                }
                "PX" => {
                    vault.set_exp(key, value, Duration::from_millis(exp));
                    success
                }
                _ => failure,
            }
        }
        _ => failure,
    }
}

fn get(cmd: Commands, vault: &mut Vault) -> String {
    if cmd.len == 2 {
        let search = cmd.list.last().unwrap();
        match vault.get(search) {
            Some(val) => PKG::wrap(val, BULK),
            None => PKG::wrap("", NULL),
        }
    } else {
        PKG::wrap("GET usage: GET <key>", BULK)
    }
}

#[cfg(test)]
mod set_tests {
    use super::*;

    fn setup(i: usize) -> (Commands, Vault) {
        let vault = Vault::new();
        let cmd = {
            match i {
                1 => Commands::new(vec![
                    "SET".to_string(),
                    "key".to_string(),
                    "value".to_string(),
                ]),
                _ => Commands::new(vec!["SET".to_string(), "key".to_string()]),
            }
        };
        (cmd, vault)
    }

    #[test]
    fn value() {
        let (cmd, mut vault) = setup(1);
        let result = execute_command(cmd, &mut vault);
        assert_eq!(result, PKG::wrap("OK", SIMPLE));
    }

    #[test]
    fn bad_usage() {
        let (cmd, mut vault) = setup(2);
        let result = execute_command(cmd, &mut vault);
        assert_ne!(result, PKG::wrap("OK", BULK));
    }
}

#[cfg(test)]
mod get_tests {
    use std::hash::Hash;

    use super::*;

    fn setup(i: usize) -> (Commands, Vault) {
        let cmd: Commands = {
            match i {
                1 => Commands::new(vec!["GET".to_string(), "key".to_string()]),
                _ => Commands::new(vec!["GET".to_string()]),
            }
        };
        let vault = Vault::new();
        (cmd, vault)
    }

    #[test]
    fn existing_key() {
        let (cmd, mut vault) = setup(1);
        vault.set("key".to_string(), "value".to_string());
        let result = execute_command(cmd, &mut vault);
        assert_eq!(result, PKG::wrap("value", BULK));
    }

    #[test]
    fn nonexisting_key() {
        let (cmd, mut vault) = setup(1);
        let result = execute_command(cmd, &mut vault);
        assert_eq!(result, PKG::wrap("", NULL));
    }

    #[test]
    fn bad_usage() {
        let (cmd, mut vault) = setup(2);
        let result = execute_command(cmd, &mut vault);
        assert_eq!(result, PKG::wrap("GET usage: GET <key>", BULK))
    }
}
