use std::env;
use std::io::prelude::*;
use std::net::TcpStream;
use std::{thread, time};
use rand::Rng;

use encryption;

fn connect_to_server(args:Vec<String>) -> std::io::Result<()> {
    let ip_plus_port = format!("{}:{}", args[3], args[4]);
    let mut stream = TcpStream::connect(ip_plus_port)?;

    random_delay(&args[5], &args[6]);

    let message_plus_key = format!("{}~{}", args[1], args[2]);
    send_message(&mut stream, message_plus_key);

    let encrypted_message = read_encrypted_message(&mut stream);

    println!("Encrypted: {}", encrypted_message);

    let reverse_key = encryption::get_reverse_key(&args[2]);
    let decrypted_message = encryption::vingenere(&reverse_key.as_str(), &encrypted_message);

    println!("Decrypted Message: {}", decrypted_message);

    Ok(())
}

fn read_encrypted_message(connection: &mut TcpStream) -> String {
    let mut encrypted_response = String::new();
    match connection.read_to_string(&mut encrypted_response) {
        Ok(bytes) => bytes,
        Err(err) => panic!("Could not read from server: {}", err),
    };

    encrypted_response
}

fn send_message(connection:&mut TcpStream, payload: String) {

    match connection.write(payload.as_bytes()) {
        Ok(bytes) => bytes,
        Err(err) => panic!("Failed to send bytes to server: {}", err),
    };

    match connection.shutdown(std::net::Shutdown::Write) {
        Ok(shut) => shut,
        Err(err) => panic!("Failed to shutdown write portion of socket: {}", err),
    };
}

fn random_delay(min: &str, max: &str) {
    let mut rng = rand::thread_rng();
    let min_seconds = min.parse().unwrap();
    let max_seconds = max.parse().unwrap();
    let random_seconds: u64 = rng.gen_range(min_seconds..=max_seconds);
    let random_delay = time::Duration::from_secs(random_seconds);
    thread::sleep(random_delay);
}

fn handle_arguments() -> Vec<String> {
    let args:Vec<String> = env::args().collect();
    if args.len() != 7 {
        println!("Invalid arguments. Should be: ./client <\"message\"> <key> <ip> <port> <min_delay> <max_delay>");
        std::process::exit(1);
    }

    if encryption::contains_non_alpha(&args[2]) {
        println!("Error: <key> must not contain any special characters");
        std::process::exit(1);
    }

    if !delay_range_valid(&args[5], &args[6]) {
        std::process::exit(1);
    }

    return args;
}
 
fn delay_range_valid(min: &str, max: &str) -> bool {
    let min_num: i32;
    let max_num: i32;
    match min.parse::<i32>() {
        Ok(num) => {
            min_num = num;
        }
        Err(_) => {
            println!("Min is not a numeber.");
            std::process::exit(1);
        } 
    }

    match max.parse::<i32>() {
        Ok(num) => {
            max_num = num;
        }
        Err(_) => {
            println!("Max is not a numeber.");
            std::process::exit(1);
        } 
    }

    if min_num < 0 || min_num > 5 || max_num < 0 || max_num > 10 {
        println!("Min must be between 0 and 5. Max must be between 0 and 10");
        return false;
    }

    if min_num > max_num {
        println!("Min must be less than or equal to max");
        return false;
    }

    return true;

}

fn main() {
    let args = handle_arguments();
    match connect_to_server(args) {
        Ok(res) => res,
        Err(err) => panic!("Faild to connected to server: {}", err),
    };
}
