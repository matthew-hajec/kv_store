use std::io::prelude::*;
use std::net;
use std::io::{Error};
use crate::kv_store;

pub struct Config {
    pub listen_addr: String, // config takes ownership of the string
    pub listen_port: u16, // u16 implements 
}

pub struct Server {
    config: Config, 
    kv: kv_store::KVStore,
}

impl Server {
    pub fn start(&self) -> Result<(), Error> {
        let full_addr = self.build_full_addr();

        println!(
            "Attempting to listen on {}", 
            full_addr, 
        );

        let listener = net::TcpListener::bind(full_addr).unwrap();

        for stream in listener.incoming() {
            match stream {
                Ok(stream) => {
                    println!("Established connection");
                    self.handle_connection(stream);
                },
                Err(_e) => {
                    println!("Failed to establish connection");
                }
            }
        }

        return Ok(());
    }

    fn handle_connection(&self, mut stream: net::TcpStream) {
        let mut read_buf: [u8; 4096] = [0; 4096];
        let mut command_buf: [u8; 65536] = [0; 65536];
        let mut command_buf_pos: usize = 0;

        loop {
            match stream.read(&mut read_buf) {
                Ok(bytes_read) => {
                    let source_slice = &read_buf[0..bytes_read];

                    let start = command_buf_pos;
                    let end = command_buf_pos + bytes_read;
                    command_buf_pos += end - start;
                    
                    if command_buf_pos > command_buf.len() {
                        let _ = stream.write(b"FAIL COMMAND_TOO_BIG");
                        break;
                    }

                    let target_slice = &mut command_buf[start..end];

                    target_slice.copy_from_slice(source_slice);


                    println!("data read so far {}", command_buf_pos.to_string());
                },
                Err(_) => break,
            }
        }
    }

    fn build_full_addr(&self) -> String {
        format!("{}:{}", self.config.listen_addr, self.config.listen_port)
    }
}

pub fn build(config: Config) -> Server {
    let kv = kv_store::build();
    Server { config, kv }
}