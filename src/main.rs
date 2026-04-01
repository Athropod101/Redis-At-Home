#![allow(unused_imports)]

use std::{
    env,
    io::{Read, Write},
    net::TcpListener,
};

fn main() {
    let args: Vec<String> = env::args().collect();
    let mut port: usize = 6379;
    if (args.len() > 1) && (args[1] == "Local") {
        port = 1225;
    }
    let listener = TcpListener::bind(format!("localhost:{}", port)).unwrap();

    for stream in listener.incoming() {
        match stream {
            Ok(mut stream) => {
                // Server-Side Logging
                println!("accepted new connection");

                // Client-Side Handling
                let mut buf = [0; 512];
                loop {
                    let byte_count = stream.read(&mut buf).unwrap();
                    if byte_count == 0 {
                        break;
                    }
                    println!("Received {} Bytes", byte_count);
                    stream.write_all(b"+PONG\r\n").unwrap();
                }
            }
            Err(e) => {
                println!("error: {}", e);
            }
        }
    }
}
