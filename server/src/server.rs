//! Web server: the panel page, and a WebSocket carrying telemetry out and
//! button presses in.

use crate::config::{Button, Config, Mode, Page};
use crate::editor;
use crate::input::{self, Presses};
use axum::extract::ws::{Message, Utf8Bytes, WebSocket, WebSocketUpgrade};
use axum::extract::State;
use axum::http::{header, HeaderMap, StatusCode};
use axum::response::{Html, IntoResponse, Response};
use axum::routing::get;
use axum::Router;
use qrcode::render::unicode::Dense1x2;
use serde::{Deserialize, Serialize};
use std::io::IsTerminal;
use std::net::{IpAddr, SocketAddr};
use std::path::PathBuf;
use std::sync::Arc;
use std::time::{Duration, Instant};
use tokio::net::{TcpListener, UdpSocket};
use tokio::sync::watch;

/// Where the plugin sends telemetry datagrams.
pub const TELEMETRY_ADDR: &str = "127.0.0.1:25801";
/// How long a "tap" button stays down: long enough to span a few game frames.
const TAP: Duration = Duration::from_millis(80);
/// UDP port where the Android app asks who runs a panel. Always this one, as
/// the app cannot know about a different `listen` port before it gets an answer.
const DISCOVERY_PORT: u16 = 25800;
const DISCOVERY_QUESTION: &[u8] = b"ets2-panel?";
/// Both sides expect to hear from each other this often; a phone that drops off
/// the Wi-Fi does not close its connection.
const PING_INTERVAL: Duration = Duration::from_secs(1);
/// Well within the plugin's timeout for axes.
const AXIS_REPEAT: Duration = Duration::from_millis(250);
const CLIENT_TIMEOUT: Duration = Duration::from_secs(4);

pub struct App {
    /// Latest telemetry datagram. Slow clients skip to the newest one.
    telemetry: watch::Sender<Utf8Bytes>,
    presses: Arc<Presses>,
    /// Replaced when the editor saves; every panel then gets the new ones.
    pub pages: watch::Sender<Arc<Vec<Page>>>,
    pub config_path: PathBuf,
}

#[derive(Deserialize)]
#[serde(tag = "t", rename_all = "lowercase")]
enum ClientMessage {
    Down { id: String },
    Up { id: String },
    /// A slider moved; from 0 to 1.
    Set { id: String, value: f32 },
    Pong,
}

/// Sent besides the telemetry, which is forwarded as the plugin wrote it.
#[derive(Serialize)]
#[serde(tag = "t", rename_all = "lowercase")]
enum ServerMessage<'a> {
    Config { pages: &'a [Page] },
    Ping,
}

pub async fn serve(config: Config, config_path: PathBuf) -> Result<(), String> {
    let udp = UdpSocket::bind(TELEMETRY_ADDR)
        .await
        .map_err(|e| format!("cannot listen on {TELEMETRY_ADDR} (is ets2-panel already running?): {e}"))?;
    let listener =
        TcpListener::bind(config.listen).await.map_err(|e| format!("cannot listen on {}: {e}", config.listen))?;
    let presses = Arc::new(Presses::new(input::open(&config)?));
    if let Some(warning) = config.missing_fields() {
        println!("Warning: {warning}");
    }

    let app = Arc::new(App {
        telemetry: watch::Sender::new(Utf8Bytes::default()),
        presses: presses.clone(),
        pages: watch::Sender::new(Arc::new(config.pages)),
        config_path,
    });
    tokio::spawn(receive_telemetry(udp, app.clone()));
    tokio::spawn(repeat_axes(presses.clone()));

    let port = config.listen.port();
    if config.listen.ip().is_unspecified() {
        match UdpSocket::bind((config.listen.ip(), DISCOVERY_PORT)).await {
            Ok(socket) => drop(tokio::spawn(answer_discovery(socket, port))),
            Err(error) => eprintln!("the Android app will not find this PC by itself: {error}"),
        }
        println!("Panel on this PC:  http://localhost:{port}");
        println!("Change buttons:    http://localhost:{port}/edit");
        match lan_ip() {
            Some(ip) => {
                let url = format!("http://{ip}:{port}");
                println!("Panel on a phone:  {url}");
                if std::io::stdout().is_terminal() {
                    println!("\n{}", qr_code(&url)?);
                }
            }
            None => println!("Could not find this PC's network address; is it connected to a network?"),
        }
    } else {
        println!("Panel:  http://{}", config.listen);
    }

    let router = Router::new().route("/", get(page)).route("/clusters.js", get(clusters)).route("/ws", get(upgrade)).merge(editor::routes()).with_state(app);
    let router = router.into_make_service_with_connect_info::<SocketAddr>();
    let result = tokio::select! {
        result = axum::serve(listener, router) => result.map_err(|e| e.to_string()),
        () = closed_by_user() => Ok(()),
    };
    // The game would otherwise keep them pressed.
    presses.release_all();
    result
}

/// Ctrl+C, or on Windows also closing the console window.
async fn closed_by_user() {
    #[cfg(windows)]
    if let Ok(mut window) = tokio::signal::windows::ctrl_close() {
        tokio::select! {
            _ = window.recv() => {}
            _ = tokio::signal::ctrl_c() => {}
        }
        return;
    }
    let _ = tokio::signal::ctrl_c().await;
}

/// Drawn with light blocks, for the usual dark terminal background.
fn qr_code(url: &str) -> Result<String, String> {
    let code = qrcode::QrCode::new(url).map_err(|e| e.to_string())?;
    Ok(code.render::<Dense1x2>().dark_color(Dense1x2::Light).light_color(Dense1x2::Dark).build())
}

/// Address of the interface used for outgoing traffic. Connecting a UDP socket
/// only picks a route; nothing is sent.
fn lan_ip() -> Option<IpAddr> {
    let socket = std::net::UdpSocket::bind("0.0.0.0:0").ok()?;
    socket.connect("8.8.8.8:80").ok()?;
    Some(socket.local_addr().ok()?.ip())
}

/// Answers `ets2-panel <port> <name of this PC>`.
async fn answer_discovery(socket: UdpSocket, port: u16) {
    let name = std::env::var("COMPUTERNAME").unwrap_or_default();
    let answer = format!("ets2-panel {port} {name}");
    let mut buffer = [0u8; 64];
    loop {
        // Errors are about earlier answers that did not arrive; nothing to do.
        if let Ok((length, from)) = socket.recv_from(&mut buffer).await {
            if &buffer[..length] == DISCOVERY_QUESTION {
                let _ = socket.send_to(answer.as_bytes(), from).await;
            }
        }
    }
}

async fn repeat_axes(presses: Arc<Presses>) {
    let mut interval = tokio::time::interval(AXIS_REPEAT);
    loop {
        interval.tick().await;
        presses.repeat_axes();
    }
}

async fn receive_telemetry(udp: UdpSocket, app: Arc<App>) {
    let mut buffer = [0u8; 4096];
    loop {
        match udp.recv(&mut buffer).await {
            Ok(length) => {
                if let Ok(text) = std::str::from_utf8(&buffer[..length]) {
                    app.telemetry.send_replace(text.into());
                }
            }
            Err(error) => eprintln!("telemetry: {error}"),
        }
    }
}

async fn page() -> Html<&'static str> {
    Html(include_str!("page.html"))
}

async fn clusters() -> impl IntoResponse {
    ([(header::CONTENT_TYPE, "text/javascript; charset=utf-8")], include_str!("clusters.js"))
}

async fn upgrade(State(app): State<Arc<App>>, headers: HeaderMap, ws: WebSocketUpgrade) -> Response {
    if !same_origin(&headers) {
        return StatusCode::FORBIDDEN.into_response();
    }
    ws.on_upgrade(move |socket| client(socket, app))
}

/// Browsers let any website open a WebSocket to this PC. Only accept our own
/// page, so other sites cannot press buttons.
pub fn same_origin(headers: &HeaderMap) -> bool {
    let text = |name| headers.get(name).and_then(|v| v.to_str().ok());
    match (text(header::ORIGIN), text(header::HOST)) {
        (None, _) => true, // not a browser
        (Some(origin), Some(host)) => origin.strip_prefix("http://") == Some(host),
        _ => false,
    }
}

async fn client(socket: WebSocket, app: Arc<App>) {
    let mut held = Vec::new();
    talk(socket, &app, &mut held).await;
    for button in held {
        app.presses.let_go(&button);
    }
}

/// Runs until the connection is closed or goes silent. `held` is what this
/// client is still holding down.
async fn talk(mut socket: WebSocket, app: &App, held: &mut Vec<Button>) {
    let mut pages = app.pages.subscribe();
    pages.mark_changed(); // send the current ones first
    let mut telemetry = app.telemetry.subscribe();
    let mut ping = tokio::time::interval(PING_INTERVAL);
    let mut last_heard = Instant::now();
    loop {
        tokio::select! {
            changed = telemetry.changed() => {
                let text = telemetry.borrow_and_update().clone();
                if changed.is_err() || socket.send(Message::Text(text)).await.is_err() {
                    return;
                }
            }
            changed = pages.changed() => {
                let pages = pages.borrow_and_update().clone();
                if changed.is_err() || send(&mut socket, &ServerMessage::Config { pages: &pages }).await.is_err() {
                    return;
                }
            }
            _ = ping.tick() => {
                if last_heard.elapsed() > CLIENT_TIMEOUT || send(&mut socket, &ServerMessage::Ping).await.is_err() {
                    return;
                }
            }
            message = socket.recv() => {
                last_heard = Instant::now();
                match message {
                    Some(Ok(Message::Text(text))) => handle(app, &text, held),
                    Some(Ok(_)) => {}
                    Some(Err(_)) | None => return,
                }
            }
        }
    }
}

async fn send(socket: &mut WebSocket, message: &ServerMessage<'_>) -> Result<(), axum::Error> {
    let text = serde_json::to_string(message).map_err(axum::Error::new)?;
    socket.send(Message::Text(text.into())).await
}

fn handle(app: &App, text: &str, held: &mut Vec<Button>) {
    let (id, value) = match serde_json::from_str(text) {
        Ok(ClientMessage::Down { id }) => (id, 1.0),
        Ok(ClientMessage::Up { id }) => (id, 0.0),
        Ok(ClientMessage::Set { id, value }) => (id, value),
        Ok(ClientMessage::Pong) => return,
        Err(error) => return eprintln!("ignored a message from the panel: {error}"),
    };
    // Looked up first: the editor may have changed or removed a held button.
    let held_at = held.iter().position(|b| b.id == id);
    if value <= 0.0 {
        if let Some(at) = held_at {
            app.presses.let_go(&held.remove(at));
        }
        return;
    }
    let pages = app.pages.borrow().clone();
    let Some(button) = pages.iter().flat_map(|p| &p.buttons).find(|b| b.id == id) else {
        return eprintln!("ignored unknown button {id:?}");
    };
    match button.mode {
        Mode::Tap => {
            app.presses.press(button);
            let (presses, button) = (app.presses.clone(), button.clone());
            tokio::spawn(async move {
                tokio::time::sleep(TAP).await;
                presses.release(&button);
            });
        }
        Mode::Hold if held_at.is_none() => {
            held.push(button.clone());
            app.presses.press(button);
        }
        Mode::Hold => {}
        Mode::Slider | Mode::Lever => {
            if held_at.is_none() {
                held.push(button.clone());
            }
            app.presses.slide(button, value);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn headers(origin: Option<&str>) -> HeaderMap {
        let mut headers = HeaderMap::new();
        headers.insert(header::HOST, "192.168.1.5:25800".parse().unwrap());
        if let Some(origin) = origin {
            headers.insert(header::ORIGIN, origin.parse().unwrap());
        }
        headers
    }

    #[test]
    fn only_our_own_page_may_connect() {
        assert!(same_origin(&headers(None)));
        assert!(same_origin(&headers(Some("http://192.168.1.5:25800"))));
        assert!(!same_origin(&headers(Some("http://example.com"))));
        assert!(!same_origin(&headers(Some("null"))));
    }
}
