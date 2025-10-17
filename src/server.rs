use std::net::TcpListener;
use std::io::{Read};
use crate::http::{Request, Response, StatusCode};


pub struct Server {
    addr: String,
}

impl Server {
    pub fn new(addr: String) -> Self {
        Server {
            addr
        }
    }

    pub fn run(self) {
        println!("Listening on {}", self.addr);
        let listener = TcpListener::bind(&self.addr).unwrap();
        loop {
            match listener.accept() {
                Ok((mut stream, _)) => {
                    let mut buffer = [0; 1024];
                    match stream.read(&mut buffer) {
                        Ok(_) => {
                            println!("Received a request: {}", String::from_utf8_lossy(&buffer));

                            let response = match Request::try_from(&buffer[..]) {
                                Ok(request) => {
                                    dbg!(request);
                                    let response = Response::new(StatusCode::Ok, Some("<h1>It work!!!</h1>".to_string()));
                                    let _ = response.send(&mut stream);
                                },
                                Err(e) => {
                                    println!("Failed to parse error: {}", e);
                                    Response::new(StatusCode::BadRequest, None);
                                }
                            };

                            if let Err(e) = response.send(&mut stream) {
                                println!("Failed to send error: {}", e);
                            }
                        }
                        Err(e) => {
                            println!("Failed to read from connection: {}", e)
                        }
                    }
                }
                Err(e) => {
                    println!("Failed to establish connection: {}", e)
                }
            }
        }
    }
}
