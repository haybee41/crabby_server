use std::fs;
use std::io::prelude::*;
use std::net::TcpListener;
use std::net::TcpStream;

fn main() {
    let listener = TcpListener::bind("127.0.0.1:7878").unwrap();
    println!("🦀 Crabby Server running on http://127.0.0.1:7878");
    println!("Press Ctrl+C to stop the server");

    for stream in listener.incoming() {
        let stream = stream.unwrap();
        handle_connection(stream);
    }
}

fn handle_connection(mut stream: TcpStream) {
    let mut buffer = [0; 1024];
    stream.read(&mut buffer).unwrap();

    let request = String::from_utf8_lossy(&buffer[..]);
    let request_line = request.lines().next().unwrap_or("");

    let (status_line, filename) = if request_line.starts_with("GET / ") {
        ("HTTP/1.1 200 OK", "html/index.html")
    } else if request_line.starts_with("GET /page1") {
        ("HTTP/1.1 200 OK", "html/page1.html")
    } else if request_line.starts_with("GET /page2") {
        ("HTTP/1.1 200 OK", "html/page2.html")
    } else {
        ("HTTP/1.1 404 NOT FOUND", "html/404.html")
    };

    let contents = fs::read_to_string(filename).unwrap_or_else(|_| {
        String::from("<html><body><h1>404 - Page Not Found</h1></body></html>")
    });

    let response = format!(
        "{}\r\nContent-Length: {}\r\n\r\n{}",
        status_line,
        contents.len(),
        contents
    );

    stream.write_all(response.as_bytes()).unwrap();
    stream.flush().unwrap();
}