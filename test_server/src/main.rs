use mio::{Events, Poll, Interest, Token};
use mio::net::{TcpListener, TcpStream};
use std::io::{self, Read, Write};
use std::collections::HashMap;


fn listen_for_connections() -> std::io::Result<()> {

    // A token for our server listener.
    const SERVER_TOKEN: Token = Token(0);

    // A hash map to store our active client connections.
    let mut connections = HashMap::new();
    let mut next_token = SERVER_TOKEN.0 + 1;

    // Create a `Poll` instance and an `Events` container.
    let mut poll = Poll::new()?;
    let mut events = Events::with_capacity(128);

    // Set up the server socket.
    let addr = "127.0.0.1:8080".parse().unwrap();
    let mut server = TcpListener::bind(addr)?;

    // Register the server with the poll instance. The server is registered with
    // `Interest::READABLE` so we can be notified of incoming connections.
    poll.registry()
        .register(&mut server, SERVER_TOKEN, Interest::READABLE)?;

    println!("Listening on {}", addr);

    // The main event loop.
    loop {
        // Poll for events, blocking until an event is received.
        poll.poll(&mut events, None)?;

        // Process each event.
        for event in &events {
            match event.token() {
                // An event on the server listener indicates a new connection.
                SERVER_TOKEN => {
                    loop {
                        // Accept new connections until `WouldBlock` is returned.
                        match server.accept() {
                            Ok((mut stream, _)) => {
                                let token = Token(next_token);
                                next_token += 1;
                                println!("New connection accepted");
                                println!("Current connections: {}", connections.len() + 1);
                                // Register the new stream with read interest.
                                poll.registry().register(&mut stream, token, Interest::READABLE)?;
                                connections.insert(token, stream);
                            }
                            Err(ref e) if e.kind() == io::ErrorKind::WouldBlock => {
                                // No more connections to accept.
                                break;
                            }
                            Err(e) => return Err(e),
                        }
                    }
                }
                // An event on a client socket indicates that it is ready for I/O.
                token => {
                    if event.is_readable() {
                        handle_client(&token, &poll, &mut connections);
                    }
                }
            }
        }
    }
    Ok(())
}

fn handle_client(token: &Token, poll: &Poll, connections: &mut HashMap<Token, TcpStream>) -> std::io::Result<()> {
    let mut buffer = [0; 1024];
    let mut received_data = Vec::new();

    let mut stream = connections
        .get_mut(&token)
        .ok_or_else(|| io::Error::new(io::ErrorKind::Other, "Connection not found"))?;

    match stream.read(&mut buffer) {
        Ok(0) => {
            // Connection was closed by the client.
            println!("Connection closed with token: {:?}", token);
            poll.registry().deregister(stream)?;
            connections.remove(&token);
        }
        Ok(n) => {
            received_data.extend_from_slice(&buffer[..n]);
        }
        Err(ref e) if e.kind() == io::ErrorKind::WouldBlock => {
            // Not ready to read
        }
        Err(e) => {
            // done or error - remove from poll list
            poll.registry().deregister(stream)?;
            connections.remove(&token);
        }
    }

    if !received_data.is_empty() {
        let received_str = String::from_utf8_lossy(&received_data);
        println!("Received Data: {}", received_str);
    }

    Ok(())
}

fn main() {
    match listen_for_connections() {
        Ok(res) => res,
        Err(err) => panic!("Failed to listen to connections: {}", err),
    };
}
