use std::fs;
use std::io::{BufRead, BufReader, Write};
use std::net::{SocketAddr, TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread;

use crate::site::Site;

pub(crate) struct FolderServer {
    address: SocketAddr,
    is_closed: Arc<AtomicBool>,
}

impl FolderServer {
    pub(crate) fn serving(folder: &Path) -> Self {
        Self::start(Some(folder.to_path_buf()))
    }

    pub(crate) fn redirecting() -> Self {
        Self::start(None)
    }

    pub(crate) fn site(&self) -> Site {
        Site::at(&format!("http://{}/", self.address)).unwrap()
    }

    fn start(folder: Option<PathBuf>) -> Self {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let address = listener.local_addr().unwrap();
        let is_closed = Arc::new(AtomicBool::new(false));
        let closed = Arc::clone(&is_closed);
        thread::spawn(move || {
            for stream in listener.incoming().flatten() {
                if closed.load(Ordering::SeqCst) {
                    break;
                }
                let folder = folder.clone();
                thread::spawn(move || answer(stream, folder.as_deref()));
            }
        });
        Self { address, is_closed }
    }
}

impl Drop for FolderServer {
    fn drop(&mut self) {
        self.is_closed.store(true, Ordering::SeqCst);
        let _ = TcpStream::connect(self.address);
    }
}

fn answer(mut stream: TcpStream, folder: Option<&Path>) {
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
        .trim_start_matches('/')
        .to_owned();
    let (status, location, body) = match folder {
        None => (
            301,
            "Location: https://elsewhere.example.com/\r\n",
            Vec::new(),
        ),
        Some(_) if path.split('/').any(|part| part == "..") => (404, "", Vec::new()),
        Some(folder) => match fs::read(folder.join(&path)) {
            Ok(body) => (200, "", body),
            Err(_) => (404, "", Vec::new()),
        },
    };
    let head = format!(
        "HTTP/1.1 {status} Answer\r\n{location}Content-Length: {}\r\nConnection: close\r\n\r\n",
        body.len()
    );
    let _ = stream.write_all(head.as_bytes());
    let _ = stream.write_all(&body);
}
