//! PLOMO as one Windows program. The game page is inside the exe. The program hands it to a window
//! of the browser engine that Windows already has, over an address only this computer can reach.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
use std::env;
use std::io::{Read, Write};
use std::net::{Ipv4Addr, TcpListener, TcpStream};
use std::path::PathBuf;
use std::process::{Child, Command};
use std::sync::atomic::{AtomicU32, Ordering::Relaxed};
use std::thread;
use std::time::{Duration, Instant};

include!(concat!(env!("OUT_DIR"), "/files.rs"));

/// Progress is saved per address, so the game asks for the same port every time.
const PORT: u16 = 47116;
const HELLO: &str = "plomo is here";
/// Tells the program that the window is still open.
const ALIVE: &str = "setInterval(() => fetch('alive', { cache: 'no-store' }).catch(() => {}), 10000); fetch('alive').catch(() => {});";
/// Seconds without a sign of life before the program closes. Hidden windows only get to say hello once a minute.
const PATIENCE: u32 = 180;
static QUIET: AtomicU32 = AtomicU32::new(0);

fn kind(name: &str) -> &'static str {
    match name.rsplit('.').next().unwrap_or("") {
        "html" => "text/html; charset=utf-8",
        "js" => "text/javascript; charset=utf-8",
        "css" => "text/css; charset=utf-8",
        "webp" => "image/webp",
        "jpg" => "image/jpeg",
        "png" => "image/png",
        "mp3" => "audio/mpeg",
        "woff2" => "font/woff2",
        _ => "application/octet-stream",
    }
}
/// What to send for the first line of a request.
fn find(line: &str) -> Option<(&'static str, &'static [u8])> {
    let mut w = line.split(' ');
    if w.next() != Some("GET") { return None; }
    let name = w.next()?.split(['?', '#']).next()?.trim_start_matches('/');
    match name {
        "alive" => { QUIET.store(0, Relaxed); Some(("text/plain", HELLO.as_bytes())) }
        "alive.js" => Some((kind(name), ALIVE.as_bytes())),
        _ => { let name = if name.is_empty() { "index.html" } else { name }; FILES.iter().find(|f| f.0 == name).map(|f| (kind(name), f.1)) }
    }
}
fn serve(mut s: TcpStream) -> std::io::Result<()> {
    s.set_read_timeout(Some(Duration::from_secs(20)))?;
    s.set_write_timeout(Some(Duration::from_secs(60)))?;
    s.set_nodelay(true)?;
    let mut buf = vec![];
    let mut part = [0; 4096];
    loop {
        // One request ends with an empty line. Anything after it is the start of the next.
        let end = loop {
            if let Some(i) = buf.windows(4).position(|w| w == b"\r\n\r\n") { break i + 4; }
            if buf.len() > 32768 { return Ok(()); }
            let n = s.read(&mut part)?;
            if n == 0 { return Ok(()); }
            buf.extend_from_slice(&part[..n]);
        };
        let head = String::from_utf8_lossy(&buf[..end]).into_owned();
        buf.drain(..end);
        let (code, (kind, body)) = match find(head.lines().next().unwrap_or("")) { Some(f) => ("200 OK", f), None => ("404 Not Found", ("text/plain", &b"not here"[..])) };
        write!(s, "HTTP/1.1 {code}\r\nContent-Type: {kind}\r\nContent-Length: {}\r\nCache-Control: no-cache\r\nX-Content-Type-Options: nosniff\r\n\r\n", body.len())?;
        s.write_all(body)?;
    }
}
/// Is another copy of the game already answering on this port?
fn ours(port: u16) -> bool {
    let ask = || -> std::io::Result<bool> {
        let mut s = TcpStream::connect_timeout(&(Ipv4Addr::LOCALHOST, port).into(), Duration::from_millis(600))?;
        s.set_read_timeout(Some(Duration::from_millis(600)))?;
        s.write_all(b"GET /alive HTTP/1.1\r\nHost: 127.0.0.1\r\n\r\n")?;
        let (mut all, mut part) = (vec![], [0; 1024]);
        while !String::from_utf8_lossy(&all).contains(HELLO) {
            let n = s.read(&mut part)?;
            if n == 0 || all.len() > 4096 { return Ok(false); }
            all.extend_from_slice(&part[..n]);
        }
        Ok(true)
    };
    ask().unwrap_or(false)
}
/// Opens the game in a window of its own, or in the usual browser when neither Edge nor Chrome is there.
fn window(url: &str) -> Option<Child> {
    let home = env::var_os("LOCALAPPDATA").map_or_else(env::temp_dir, PathBuf::from).join("Plomo").join("window");
    let _ = std::fs::create_dir_all(&home);
    for exe in ["Microsoft\\Edge\\Application\\msedge.exe", "Google\\Chrome\\Application\\chrome.exe", "BraveSoftware\\Brave-Browser\\Application\\brave.exe"] {
        for root in ["ProgramFiles(x86)", "ProgramFiles", "LOCALAPPDATA"] {
            let Some(path) = env::var_os(root).map(|r| PathBuf::from(r).join(exe)) else { continue };
            if !path.is_file() { continue; }
            let c = Command::new(path)
                .arg(format!("--app={url}"))
                .arg(format!("--user-data-dir={}", home.display()))
                .args(["--no-first-run", "--no-default-browser-check", "--disable-background-mode", "--disable-sync", "--start-maximized", "--autoplay-policy=no-user-gesture-required", "--force_high_performance_gpu"])
                .spawn();
            if let Ok(c) = c { return Some(c); }
        }
    }
    if cfg!(windows) { let _ = Command::new("rundll32").args(["url.dll,FileProtocolHandler", url]).spawn(); }
    None
}
fn main() {
    // "--serve" only answers and opens no window, for testing.
    let quiet = env::args().any(|a| a == "--serve");
    let mut door = None;
    for port in PORT..PORT + 20 {
        if let Ok(l) = TcpListener::bind((Ipv4Addr::LOCALHOST, port)) { door = Some((l, port)); break; }
        if ours(port) { if !quiet { window(&format!("http://127.0.0.1:{port}/")); } return; }
    }
    let Some((door, port)) = door else { return };
    thread::spawn(move || for s in door.incoming().flatten() { thread::spawn(move || serve(s)); });
    if quiet { loop { thread::park(); } }
    let start = Instant::now();
    let mut w = window(&format!("http://127.0.0.1:{port}/"));
    // Counting seconds that really passed here keeps the game open when the computer sleeps.
    while QUIET.fetch_add(1, Relaxed) < PATIENCE {
        thread::sleep(Duration::from_secs(1));
        if let Some(c) = &mut w {
            if let Ok(Some(_)) = c.try_wait() {
                // Closed by the player. A window that ends at once has handed the game to one that was already open.
                if start.elapsed() > Duration::from_secs(8) { return; }
                w = None;
            }
        }
    }
}
