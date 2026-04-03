#![allow(unused_imports)]
#![allow(const_item_mutation)]

use std::{
    collections::HashMap,
    env,
    io::{Read, Write},
    net::TcpListener,
    thread,
};

mod resp;
use resp::*;

mod commands;
use commands::*;

const BUFF: usize = 512;
fn main() {
    // Let me use a custom number outside of codecrafters submissions!!!
    let port: u16 = {
        let args: Vec<String> = env::args().collect();
        if (args.len() > 1) && (args[1] == "Local") {
            1225
        } else {
            6379
        }
    };

    let listener = TcpListener::bind(format!("localhost:{}", port)).unwrap();
    for stream in listener.incoming() {
        let _request = thread::spawn(move || match stream {
            Ok(mut stream) => {
                println!("Connection established.");
                let mut byte_stream: [u8; BUFF] = [0; BUFF];
                let mut vault: HashMap<String, String> = HashMap::new();
                loop {
                    let byte_count = stream.read(&mut byte_stream).unwrap();
                    if byte_count == 0 {
                        println!("Client disconnected.");
                        break;
                    }

                    let command = parse_cli(&str::from_utf8(&byte_stream).unwrap());
                    if command.is_none() {
                        println!("Caught none");
                    } else {
                        println!("Caught something");
                        let response = execute_command(command.unwrap(), &mut vault);
                        stream.write_all(response.as_bytes()).unwrap();
                    }
                }
            }
            Err(e) => {
                println!("error: {}", e);
            }
        });
    }
}
