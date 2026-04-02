#![allow(unused_imports)]
#![allow(const_item_mutation)]

use std::{
    env,
    io::{Read, Write},
    net::TcpListener,
    thread,
};

mod resp;

const BUFF: [u8; 512] = [0; 512];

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
        let _request = thread::spawn(|| match stream {
            Ok(mut stream) => {
                println!("Connection established.");
                loop {
                    let byte_count = stream.read(&mut BUFF).unwrap();
                    if byte_count == 0 {
                        println!("Client disconnected.");
                        break;
                    }
                    println!("Received {} Bytes", byte_count);
                    stream.write_all(b"+PONG\r\n").unwrap();
                }
            }
            Err(e) => {
                println!("error: {}", e);
            }
        });
    }
}
