use std::collections::BTreeMap;
use std::io::{BufRead, BufReader, Write};
use std::net::{SocketAddr, TcpListener, TcpStream};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, PoisonError};
use std::thread;
use std::time::Duration;

#[derive(Clone)]
pub(crate) struct Answer {
    pub(crate) status: u16,
    pub(crate) body: Vec<u8>,
    pub(crate) delay: Duration,
    pub(crate) location: Option<String>,
}

impl Answer {
    pub(crate) fn ok(body: impl Into<Vec<u8>>) -> Self {
        Self {
            status: 200,
            body: body.into(),
            delay: Duration::ZERO,
            location: None,
        }
    }
}

type Routes = Arc<Mutex<BTreeMap<String, Answer>>>;

pub(crate) struct CatalogServer {
    address: SocketAddr,
    routes: Routes,
    requests: Arc<Mutex<Vec<Vec<String>>>>,
    is_closed: Arc<AtomicBool>,
}

impl CatalogServer {
    pub(crate) fn start() -> Self {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let address = listener.local_addr().unwrap();
        let routes: Routes = Arc::new(Mutex::new(BTreeMap::new()));
        let requests = Arc::new(Mutex::new(Vec::new()));
        let is_closed = Arc::new(AtomicBool::new(false));
        let (served, seen, closed) = (
            Arc::clone(&routes),
            Arc::clone(&requests),
            Arc::clone(&is_closed),
        );
        thread::spawn(move || {
            for stream in listener.incoming().flatten() {
                if closed.load(Ordering::SeqCst) {
                    break;
                }
                let (served, seen) = (Arc::clone(&served), Arc::clone(&seen));
                thread::spawn(move || answer(stream, &served, &seen));
            }
        });
        Self {
            address,
            routes,
            requests,
            is_closed,
        }
    }

    pub(crate) fn base(&self) -> String {
        format!("http://{}/", self.address)
    }

    pub(crate) fn serve(&self, path: &str, answer: Answer) {
        locked(&self.routes).insert(path.to_owned(), answer);
    }

    pub(crate) fn requests(&self) -> Vec<Vec<String>> {
        locked(&self.requests).clone()
    }

    pub(crate) fn paths(&self) -> Vec<String> {
        self.requests()
            .iter()
            .filter_map(|head| head.first()?.split(' ').nth(1).map(str::to_owned))
            .collect()
    }
}

impl Drop for CatalogServer {
    fn drop(&mut self) {
        self.is_closed.store(true, Ordering::SeqCst);
        let _ = TcpStream::connect(self.address);
    }
}

fn answer(mut stream: TcpStream, routes: &Routes, seen: &Mutex<Vec<Vec<String>>>) {
    let mut reader = BufReader::new(stream.try_clone().unwrap());
    let mut head = Vec::new();
    loop {
        let mut line = String::new();
        if reader.read_line(&mut line).is_err() || line.trim_end().is_empty() {
            break;
        }
        head.push(line.trim_end().to_owned());
    }
    let path = head
        .first()
        .and_then(|line| line.split(' ').nth(1))
        .unwrap_or_default()
        .to_owned();
    locked(seen).push(head);
    let answer = locked(routes).get(&path).cloned().unwrap_or(Answer {
        status: 404,
        body: Vec::new(),
        delay: Duration::ZERO,
        location: None,
    });
    thread::sleep(answer.delay);
    let location = answer
        .location
        .map(|location| format!("Location: {location}\r\n"))
        .unwrap_or_default();
    let head = format!(
        "HTTP/1.1 {} Answer\r\n{location}Content-Length: {}\r\nConnection: close\r\n\r\n",
        answer.status,
        answer.body.len()
    );
    let _ = stream.write_all(head.as_bytes());
    let _ = stream.write_all(&answer.body);
}

fn locked<Held>(mutex: &Mutex<Held>) -> std::sync::MutexGuard<'_, Held> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}
