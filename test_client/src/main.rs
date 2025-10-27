use std::io::prelude::*;
use std::net::TcpStream;


fn connect_to_server() -> std::io::Result<()> {

    let mut stream = TcpStream::connect("127.0.0.1:8080")?;

    let payload = "Hello world";

    match stream.write(payload.as_bytes()) {
        Ok(bytes) => bytes,
        Err(err) => panic!("Failed to send bytes to server: {}", err),
    };

    Ok(())
}

fn main() {
    match connect_to_server() {
        Ok(res) => res,
        Err(err) => panic!("Faild to connected to server: {}", err),
    };
}
