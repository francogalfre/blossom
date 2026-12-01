use std::io::{BufRead, BufReader, Write};
use std::net::{SocketAddr, TcpListener, TcpStream};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

const LARGE_BODY_SIZE: usize = 1024 * 1024 + 1;
const SILENCE: Duration = Duration::from_secs(5);

pub(super) struct Server {
    address: SocketAddr,
    requests: Arc<Mutex<Vec<String>>>,
    is_closed: Arc<AtomicBool>,
}

impl Server {
    pub(super) fn start() -> Self {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let address = listener.local_addr().unwrap();
        let requests = Arc::new(Mutex::new(Vec::new()));
        let is_closed = Arc::new(AtomicBool::new(false));
        let (seen, closed) = (Arc::clone(&requests), Arc::clone(&is_closed));
        thread::spawn(move || {
            for stream in listener.incoming().flatten() {
                if closed.load(Ordering::SeqCst) {
                    break;
                }
                let seen = Arc::clone(&seen);
                thread::spawn(move || answer(stream, &seen, address));
            }
        });
        Self {
            address,
            requests,
            is_closed,
        }
    }

    pub(super) fn url(&self, path: &str) -> String {
        format!("http://{}{path}", self.address)
    }

    pub(super) fn port(&self) -> u16 {
        self.address.port()
    }

    pub(super) fn requests(&self) -> Vec<String> {
        self.requests.lock().unwrap().clone()
    }
}

impl Drop for Server {
    fn drop(&mut self) {
        self.is_closed.store(true, Ordering::SeqCst);
        let _ = TcpStream::connect(self.address);
    }
}

fn answer(mut stream: TcpStream, seen: &Mutex<Vec<String>>, address: SocketAddr) {
    let mut lines = BufReader::new(stream.try_clone().unwrap()).lines();
    let Some(Ok(request)) = lines.next() else {
        return;
    };
    for header in lines.by_ref() {
        if header.is_ok_and(|header| header.is_empty()) {
            break;
        }
    }
    seen.lock().unwrap().push(request.clone());

    let response = match request.split(' ').nth(1) {
        Some("/redirect") => format!(
            "HTTP/1.1 302 Found\r\nLocation: http://{address}/secret\r\nContent-Length: 0\r\nConnection: close\r\n\r\n"
        ),
        Some("/large") => format!(
            "HTTP/1.1 200 OK\r\nContent-Length: {LARGE_BODY_SIZE}\r\nConnection: close\r\n\r\n{}",
            "x".repeat(LARGE_BODY_SIZE)
        ),
        Some("/headers") => {
            let body = "headers";
            let foreign = String::from_utf8_lossy(&[0xc3, 0xa9]);
            format!(
                "HTTP/1.1 200 OK\r\nX-RateLimit-Remaining: 42\r\nSet-Cookie: session=secret\r\nX-Long: {}\r\nX-Foreign: caf{foreign}\r\nX-Twice: first\r\nX-Twice: second\r\nX-Unasked: hello\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                "a".repeat(257),
                body.len()
            )
        }
        Some("/silent") => {
            thread::sleep(SILENCE);
            return;
        }
        _ => "HTTP/1.1 200 OK\r\nContent-Length: 5\r\nConnection: close\r\n\r\nsunny".to_owned(),
    };
    let _ = stream.write_all(response.as_bytes());
}
