use std::{
    io::{BufRead, BufReader, Read, Write},
    net::{TcpListener, TcpStream},
    sync::{
        atomic::{AtomicU64, Ordering},
        mpsc, Arc, Mutex,
    },
    thread,
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};

const ADDR: &str = "127.0.0.1:7878";
const THREADS: usize = 4;
const MAX_BODY: usize = 8 * 1024;
const MAX_NOTE_CHARS: usize = 500;

// ─── Thread pool ──────────────────────────────────────────────────────────────

type Job = Box<dyn FnOnce() + Send + 'static>;

fn spawn_pool(size: usize) -> mpsc::Sender<Job> {
    let (tx, rx) = mpsc::channel::<Job>();
    let rx = Arc::new(Mutex::new(rx));
    for _ in 0..size {
        let rx = Arc::clone(&rx);
        thread::spawn(move || {
            // The lock is released right after recv(), before the job runs.
            while let Ok(job) = rx.lock().unwrap().recv() {
                job();
            }
        });
    }
    tx
}

// ─── State ────────────────────────────────────────────────────────────────────

struct State {
    start: Instant,
    hits: AtomicU64,
    notes: Mutex<Vec<(u64, String)>>, // (unix timestamp, text)
}

impl State {
    fn new() -> Self {
        Self { start: Instant::now(), hits: AtomicU64::new(0), notes: Mutex::new(Vec::new()) }
    }

    fn add_note(&self, text: String) {
        let ts = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_secs();
        self.notes.lock().unwrap().push((ts, text));
    }
}

// ─── HTTP ─────────────────────────────────────────────────────────────────────

struct Request {
    method: String,
    path: String,
    body: String,
}

fn read_request(stream: &TcpStream) -> Option<Request> {
    let mut reader = BufReader::new(stream);
    let mut line = String::new();

    reader.read_line(&mut line).ok()?;
    let mut parts = line.split_whitespace();
    let method = parts.next()?.to_string();
    let path = parts.next()?.split('?').next()?.to_string();

    // Headers: we only care about Content-Length.
    let mut content_length: usize = 0;
    loop {
        line.clear();
        reader.read_line(&mut line).ok()?;
        let header = line.trim();
        if header.is_empty() {
            break;
        }
        if let Some((key, value)) = header.split_once(':') {
            if key.eq_ignore_ascii_case("content-length") {
                content_length = value.trim().parse().ok()?;
            }
        }
    }

    if content_length > MAX_BODY {
        return None;
    }
    let mut buf = vec![0u8; content_length];
    reader.read_exact(&mut buf).ok()?;

    Some(Request { method, path, body: String::from_utf8_lossy(&buf).into_owned() })
}

fn http(status: &str, content_type: &str, body: &str) -> String {
    format!(
        "HTTP/1.1 {status}\r\nContent-Type: {content_type}; charset=utf-8\r\n\
         Content-Length: {}\r\nConnection: close\r\n\r\n{body}",
        body.len()
    )
}

fn redirect(to: &str) -> String {
    format!("HTTP/1.1 303 See Other\r\nLocation: {to}\r\nContent-Length: 0\r\nConnection: close\r\n\r\n")
}

// ─── Form helpers ─────────────────────────────────────────────────────────────

fn url_decode(s: &str) -> String {
    let b = s.as_bytes();
    let mut out = Vec::with_capacity(b.len());
    let mut i = 0;
    while i < b.len() {
        match b[i] {
            b'+' => out.push(b' '),
            b'%' if i + 2 < b.len() => {
                let hex = std::str::from_utf8(&b[i + 1..i + 3]).ok();
                match hex.and_then(|h| u8::from_str_radix(h, 16).ok()) {
                    Some(v) => {
                        out.push(v);
                        i += 2;
                    }
                    None => out.push(b'%'),
                }
            }
            c => out.push(c),
        }
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

fn form_value(body: &str, key: &str) -> Option<String> {
    body.split('&').find_map(|pair| {
        let (k, v) = pair.split_once('=')?;
        (k == key).then(|| url_decode(v))
    })
}

fn html_escape(s: &str) -> String {
    s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;")
}

// ─── Router ───────────────────────────────────────────────────────────────────

fn route(req: &Request, state: &State) -> String {
    let hits = state.hits.fetch_add(1, Ordering::Relaxed) + 1;

    match (req.method.as_str(), req.path.as_str()) {
        ("GET", "/") => http("200 OK", "text/html", &home_page(state, hits)),
        ("GET", "/notes") => http("200 OK", "text/html", &notes_page(state)),
        ("GET", "/status") => http("200 OK", "application/json", &status_json(state, hits)),
        ("POST", "/notes") => {
            if let Some(note) = form_value(&req.body, "note") {
                let note: String = note.trim().chars().take(MAX_NOTE_CHARS).collect();
                if !note.is_empty() {
                    state.add_note(note);
                }
            }
            // Redirect so refreshing the page doesn't re-submit the form.
            redirect("/notes")
        }
        ("GET", _) => http("404 Not Found", "text/plain", "404 Not Found"),
        _ => http("405 Method Not Allowed", "text/plain", "405 Method Not Allowed"),
    }
}

// ─── Views ────────────────────────────────────────────────────────────────────

const STYLE: &str = "
*{box-sizing:border-box;margin:0;padding:0}
body{font-family:system-ui,sans-serif;background:#0f172a;color:#e2e8f0;padding:2rem;max-width:720px;margin:auto}
h1{color:#38bdf8;margin-bottom:1rem}
h2{color:#7dd3fc;margin-bottom:.75rem}
nav{margin-bottom:1.5rem}
nav a{color:#94a3b8;text-decoration:none;margin-right:1.5rem}
nav a:hover{color:#38bdf8}
.card{background:#1e293b;border:1px solid #334155;border-radius:12px;padding:1.5rem;margin-top:1.5rem}
.row{display:flex;justify-content:space-between;padding:.4rem 0;border-bottom:1px solid #334155}
.row:last-child{border:none}
form{display:flex;gap:.5rem}
input{flex:1;background:#0f172a;border:1px solid #475569;color:#e2e8f0;border-radius:6px;padding:.5rem .75rem}
button{background:#0ea5e9;color:#fff;border:none;border-radius:6px;padding:.5rem 1.2rem;cursor:pointer;font-weight:600}
.note{background:#0f172a;border-left:3px solid #38bdf8;border-radius:4px;padding:.6rem .9rem;margin-bottom:.5rem}
.note time{color:#64748b;font-size:.75rem;display:block}
.muted{color:#64748b}
";

fn page(title: &str, body: &str) -> String {
    format!(
        "<!DOCTYPE html><html lang=\"en\"><head><meta charset=\"UTF-8\">\
         <meta name=\"viewport\" content=\"width=device-width,initial-scale=1\">\
         <title>{title}</title><style>{STYLE}</style></head><body>\
         <nav><a href=\"/\">Home</a><a href=\"/notes\">Notes</a><a href=\"/status\">Status</a></nav>\
         {body}</body></html>"
    )
}

fn home_page(state: &State, hits: u64) -> String {
    let s = state.start.elapsed().as_secs();
    let body = format!(
        "<h1>Rust HTTP Server</h1>
         <div class=\"card\">
           <h2>Stats</h2>
           <div class=\"row\"><span>Uptime</span><strong>{:02}:{:02}:{:02}</strong></div>
           <div class=\"row\"><span>Requests</span><strong>{hits}</strong></div>
           <div class=\"row\"><span>Threads</span><strong>{THREADS}</strong></div>
           <div class=\"row\"><span>Address</span><strong>{ADDR}</strong></div>
         </div>",
        s / 3600,
        (s % 3600) / 60,
        s % 60
    );
    page("Rust Server", &body)
}

fn notes_page(state: &State) -> String {
    let notes = state.notes.lock().unwrap();
    let list = if notes.is_empty() {
        "<p class=\"muted\">No notes yet.</p>".to_string()
    } else {
        notes
            .iter()
            .rev()
            .map(|(ts, text)| {
                let t = ts % 86400;
                format!(
                    "<div class=\"note\"><time>{:02}:{:02}:{:02} UTC</time>{}</div>",
                    t / 3600,
                    (t % 3600) / 60,
                    t % 60,
                    html_escape(text)
                )
            })
            .collect::<String>()
    };
    let body = format!(
        "<h1>Notes</h1>
         <div class=\"card\">
           <form method=\"POST\" action=\"/notes\">
             <input type=\"text\" name=\"note\" placeholder=\"Type something…\" autocomplete=\"off\" required>
             <button type=\"submit\">Post</button>
           </form>
         </div>
         <div class=\"card\"><h2>All notes ({})</h2>{list}</div>",
        notes.len()
    );
    page("Notes", &body)
}

fn status_json(state: &State, hits: u64) -> String {
    format!(
        "{{\"status\":\"ok\",\"uptime_secs\":{},\"total_requests\":{hits},\"note_count\":{},\"threads\":{THREADS}}}",
        state.start.elapsed().as_secs(),
        state.notes.lock().unwrap().len()
    )
}

// ─── Main ─────────────────────────────────────────────────────────────────────

fn main() {
    let listener = TcpListener::bind(ADDR).expect("Failed to bind");
    let pool = spawn_pool(THREADS);
    let state = Arc::new(State::new());

    println!("Listening on http://{ADDR}  (Ctrl+C to stop)");

    for stream in listener.incoming().flatten() {
        let state = Arc::clone(&state);
        let job = move || {
            let mut stream = stream;
            stream.set_read_timeout(Some(Duration::from_secs(5))).ok();
            if let Some(req) = read_request(&stream) {
                println!("{} {}", req.method, req.path);
                stream.write_all(route(&req, &state).as_bytes()).ok();
            }
        };
        pool.send(Box::new(job)).expect("Thread pool is down");
    }
}
