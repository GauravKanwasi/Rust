use std::{
    io::{BufRead, BufReader, Write},
    net::{TcpListener, TcpStream},
    sync::atomic::{AtomicU64, Ordering},
    thread,
};

static HITS: AtomicU64 = AtomicU64::new(0);

fn handle(mut stream: TcpStream) {
    // Read just the first line, e.g. "GET /status HTTP/1.1"
    let mut line = String::new();
    BufReader::new(&stream).read_line(&mut line).ok();
    let path = line.split_whitespace().nth(1).unwrap_or("/");

    let hits = HITS.fetch_add(1, Ordering::Relaxed) + 1;

    let (status, content_type, body) = match path {
        "/" => ("200 OK", "text/html", format!("<h1>Hello!</h1><p>Requests so far: {hits}</p>")),
        "/status" => ("200 OK", "application/json", format!("{{\"status\":\"ok\",\"requests\":{hits}}}")),
        _ => ("404 Not Found", "text/plain", "404 Not Found".to_string()),
    };

    let response = format!(
        "HTTP/1.1 {status}\r\nContent-Type: {content_type}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
        body.len()
    );
    stream.write_all(response.as_bytes()).ok();
}

fn main() {
    let listener = TcpListener::bind("127.0.0.1:7878").expect("Failed to bind");
    println!("Listening on http://127.0.0.1:7878");

    for stream in listener.incoming().flatten() {
        thread::spawn(|| handle(stream));
    }
}
