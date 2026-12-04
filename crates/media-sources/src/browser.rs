//! Talks to the Lumen browser extension over a WebSocket on this computer only.
//! The extension must send the pairing token first, from an extension page.

use crate::{Command, NowPlaying};
use serde::{Deserialize, Serialize};
use std::{
    net::{SocketAddr, TcpListener, TcpStream},
    sync::{
        Arc, Mutex, PoisonError,
        mpsc::{self, Receiver, Sender},
    },
    thread,
    time::{Duration, Instant},
};
use tungstenite::{
    Message, WebSocket,
    handshake::server::{ErrorResponse, Request, Response},
};

pub const PORT: u16 = 47_831;
/// A browser tab that has not reported for this long is gone.
const STALE: Duration = Duration::from_secs(6);
const MAX_ART: u64 = 8 * 1024 * 1024;

/// What the extension reports about its playing tab.
#[derive(Clone, Debug, Default, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct TabState {
    pub site: String,
    pub title: String,
    pub artist: String,
    pub album: String,
    pub art_url: String,
    pub duration_ms: u64,
    pub position_ms: u64,
    pub is_playing: bool,
}

#[derive(Deserialize)]
#[serde(tag = "type", rename_all = "camelCase")]
enum Incoming {
    Hello { token: String },
    State(TabState),
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct Outgoing {
    r#type: &'static str,
    command: CommandJson,
}

#[derive(Serialize)]
#[serde(tag = "type", rename_all = "camelCase")]
enum CommandJson {
    PlayPause,
    Next,
    Previous,
    Seek { ms: u64 },
}

impl From<Command> for CommandJson {
    fn from(command: Command) -> Self {
        match command {
            Command::PlayPause => Self::PlayPause,
            Command::Next => Self::Next,
            Command::Previous => Self::Previous,
            Command::Seek(ms) => Self::Seek { ms },
        }
    }
}

#[derive(Default)]
struct Shared {
    state: Option<(TabState, Instant)>,
    art: Option<(String, Arc<[u8]>)>,
    senders: Vec<Sender<Command>>,
}

#[derive(Clone)]
pub struct Bridge {
    shared: Arc<Mutex<Shared>>,
}

/// Only extension pages may connect. Web pages cannot fake this header.
fn extension_origin(origin: Option<&str>) -> bool {
    origin.is_some_and(|o| {
        o.starts_with("chrome-extension://")
            || o.starts_with("moz-extension://")
            || o.starts_with("safari-web-extension://")
    })
}

/// Compares in a time that does not depend on where the first difference is.
fn same(a: &str, b: &str) -> bool {
    a.len() == b.len()
        && a.bytes()
            .zip(b.bytes())
            .fold(0, |acc, (x, y)| acc | (x ^ y))
            == 0
}

impl Bridge {
    /// Starts listening on 127.0.0.1. Fails if the port is taken.
    pub fn start(token: String) -> std::io::Result<Self> {
        Self::start_on(SocketAddr::from(([127, 0, 0, 1], PORT)), token)
    }

    pub fn start_on(address: SocketAddr, token: String) -> std::io::Result<Self> {
        let listener = TcpListener::bind(address)?;
        let bridge = Self {
            shared: Arc::default(),
        };
        let accepting = bridge.clone();
        thread::spawn(move || {
            for stream in listener.incoming().flatten() {
                let (bridge, token) = (accepting.clone(), token.clone());
                thread::spawn(move || bridge.serve(stream, &token));
            }
        });
        Ok(bridge)
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, Shared> {
        self.shared.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn serve(&self, stream: TcpStream, token: &str) {
        let check = |request: &Request, response: Response| -> Result<Response, ErrorResponse> {
            let origin = request
                .headers()
                .get("origin")
                .and_then(|v| v.to_str().ok());
            if extension_origin(origin) {
                Ok(response)
            } else {
                let mut refusal =
                    ErrorResponse::new(Some("only the Lumen extension may connect".into()));
                *refusal.status_mut() = tungstenite::http::StatusCode::FORBIDDEN;
                Err(refusal)
            }
        };
        let Ok(mut socket) = tungstenite::accept_hdr(stream, check) else {
            return;
        };
        let _ = socket
            .get_ref()
            .set_read_timeout(Some(Duration::from_millis(200)));
        // The first message must be the right token.
        let paired = matches!(
            read(&mut socket),
            Some(Incoming::Hello { token: given }) if same(&given, token)
        );
        if !paired {
            let _ = socket.close(None);
            return;
        }
        let (sender, commands) = mpsc::channel();
        self.lock().senders.push(sender);
        self.talk(&mut socket, &commands);
    }

    fn talk(&self, socket: &mut WebSocket<TcpStream>, commands: &Receiver<Command>) {
        loop {
            while let Ok(command) = commands.try_recv() {
                let text = serde_json::to_string(&Outgoing {
                    r#type: "command",
                    command: command.into(),
                })
                .unwrap_or_default();
                if socket.send(Message::text(text)).is_err() {
                    return;
                }
            }
            match socket.read() {
                Ok(Message::Text(text)) => {
                    if let Ok(Incoming::State(state)) = serde_json::from_str(&text) {
                        self.lock().state = Some((state, Instant::now()));
                    }
                }
                Ok(Message::Close(_)) => return,
                Ok(_) => {}
                Err(tungstenite::Error::Io(e))
                    if matches!(
                        e.kind(),
                        std::io::ErrorKind::WouldBlock | std::io::ErrorKind::TimedOut
                    ) => {}
                Err(_) => return,
            }
        }
    }

    /// The song in the browser, if a tab reported lately.
    pub fn now_playing(&self) -> Option<NowPlaying> {
        let (state, at) = self.lock().state.clone()?;
        if at.elapsed() > STALE || state.title.is_empty() {
            return None;
        }
        let passed = if state.is_playing {
            at.elapsed().as_millis() as u64
        } else {
            0
        };
        let mut position = state.position_ms + passed;
        if state.duration_ms > 0 {
            position = position.min(state.duration_ms);
        }
        Some(NowPlaying {
            title: state.title.clone(),
            artist: state.artist.clone(),
            album: state.album.clone(),
            duration_ms: state.duration_ms,
            position_ms: position,
            is_playing: state.is_playing,
            source_id: format!("browser:{}", state.site),
            art: self.art(&state.art_url),
            lyrics: None,
        })
    }

    /// The cover for a web address, downloaded once per address.
    fn art(&self, url: &str) -> Option<Arc<[u8]>> {
        if let Some((known, bytes)) = &self.lock().art
            && known == url
        {
            return Some(bytes.clone());
        }
        if !url.starts_with("https://") {
            return None;
        }
        let bytes: Arc<[u8]> = ureq::get(url)
            .config()
            .timeout_global(Some(Duration::from_secs(8)))
            .build()
            .call()
            .ok()?
            .body_mut()
            .with_config()
            .limit(MAX_ART)
            .read_to_vec()
            .ok()?
            .into();
        self.lock().art = Some((url.into(), bytes.clone()));
        Some(bytes)
    }

    /// Sends a button press to every connected extension.
    pub fn control(&self, command: Command) {
        self.lock().senders.retain(|s| s.send(command).is_ok());
    }
}

/// A new random pairing token: 32 hex characters.
pub fn new_token() -> String {
    let mut bytes = [0_u8; 16];
    getrandom::fill(&mut bytes).expect("the system has a random source");
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

fn read(socket: &mut WebSocket<TcpStream>) -> Option<Incoming> {
    let start = Instant::now();
    while start.elapsed() < Duration::from_secs(5) {
        match socket.read() {
            Ok(Message::Text(text)) => return serde_json::from_str(&text).ok(),
            Ok(_) => {}
            Err(tungstenite::Error::Io(e))
                if matches!(
                    e.kind(),
                    std::io::ErrorKind::WouldBlock | std::io::ErrorKind::TimedOut
                ) => {}
            Err(_) => return None,
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    use tungstenite::client::IntoClientRequest;

    fn connect(
        port: u16,
        origin: &str,
    ) -> Result<WebSocket<tungstenite::stream::MaybeTlsStream<TcpStream>>, tungstenite::Error> {
        let mut request = format!("ws://127.0.0.1:{port}")
            .into_client_request()
            .unwrap();
        request
            .headers_mut()
            .insert("origin", origin.parse().unwrap());
        tungstenite::connect(request).map(|(socket, _)| socket)
    }

    fn free_port() -> u16 {
        TcpListener::bind("127.0.0.1:0")
            .unwrap()
            .local_addr()
            .unwrap()
            .port()
    }

    #[test]
    fn pairs_reports_and_takes_commands() {
        let port = free_port();
        let bridge =
            Bridge::start_on(SocketAddr::from(([127, 0, 0, 1], port)), "secret".into()).unwrap();
        let mut socket = connect(port, "chrome-extension://abc").unwrap();
        socket
            .send(Message::text(r#"{"type":"hello","token":"secret"}"#))
            .unwrap();
        socket
            .send(Message::text(
                r#"{"type":"state","site":"soundcloud","title":"Song","artist":"Me","durationMs":60000,"positionMs":1000,"isPlaying":true}"#,
            ))
            .unwrap();
        let start = Instant::now();
        while bridge.now_playing().is_none() && start.elapsed() < Duration::from_secs(3) {
            thread::sleep(Duration::from_millis(20));
        }
        let song = bridge.now_playing().unwrap();
        assert_eq!(
            (song.title.as_str(), song.source_id.as_str()),
            ("Song", "browser:soundcloud")
        );
        assert!(song.position_ms >= 1000);
        bridge.control(Command::Seek(5000));
        let reply = socket.read().unwrap().into_text().unwrap();
        assert_eq!(
            reply.as_str(),
            r#"{"type":"command","command":{"type":"seek","ms":5000}}"#
        );
    }

    #[test]
    fn refuses_web_pages_and_wrong_tokens() {
        let port = free_port();
        let bridge =
            Bridge::start_on(SocketAddr::from(([127, 0, 0, 1], port)), "secret".into()).unwrap();
        assert!(connect(port, "https://evil.example").is_err());
        let mut socket = connect(port, "moz-extension://abc").unwrap();
        socket
            .send(Message::text(r#"{"type":"hello","token":"wrong"}"#))
            .unwrap();
        let _ = socket.send(Message::text(
            r#"{"type":"state","title":"x","isPlaying":true}"#,
        ));
        thread::sleep(Duration::from_millis(300));
        assert!(bridge.now_playing().is_none());
    }

    #[test]
    fn tokens_are_random() {
        let (a, b) = (new_token(), new_token());
        assert_eq!(a.len(), 32);
        assert_ne!(a, b);
        assert!(same("abc", "abc") && !same("abc", "abd") && !same("abc", "ab"));
    }
}
