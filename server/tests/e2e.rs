//! Browser side -> server -> plugin -> fakegame, and telemetry back.
//! Uses the real ports, so it fails if ets2-panel is already running.

use futures_util::{SinkExt, StreamExt};
use serde_json::Value;
use std::io::{BufRead, BufReader};
use std::process::{Child, Command, Stdio};
use std::sync::mpsc::{channel, Receiver};
use std::time::{Duration, Instant};
use tokio::net::TcpStream;
use tokio::time::timeout;
use tokio_tungstenite::{connect_async, tungstenite::Message, MaybeTlsStream, WebSocketStream};

/// The tests share the same ports.
static PORTS: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());

struct Process(Child);

impl Drop for Process {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

fn start(command: &mut Command) -> (Process, Receiver<String>) {
    let mut child = command.stdout(Stdio::piped()).spawn().unwrap();
    let stdout = BufReader::new(child.stdout.take().unwrap());
    let (sender, lines) = channel();
    std::thread::spawn(move || stdout.lines().map_while(Result::ok).try_for_each(|line| sender.send(line)));
    (Process(child), lines)
}

fn wait_for(lines: &Receiver<String>, text: &str) {
    loop {
        // Generous: the first run compiles fakegame.
        let line = lines.recv_timeout(Duration::from_secs(120)).unwrap_or_else(|_| panic!("never saw {text:?}"));
        if line.contains(text) {
            return;
        }
    }
}

type Socket = WebSocketStream<MaybeTlsStream<TcpStream>>;

async fn send(ws: &mut Socket, t: &str, id: &str) {
    ws.send(Message::text(serde_json::json!({ "t": t, "id": id }).to_string())).await.unwrap();
}

/// Reads messages until one satisfies `wanted`.
async fn receive(ws: &mut Socket, what: &str, wanted: impl Fn(&Value) -> bool) -> Value {
    let search = async {
        loop {
            let text = ws.next().await.unwrap().unwrap().into_text().unwrap();
            let data: Value = serde_json::from_str(&text).unwrap();
            if data["t"] == "ping" {
                ws.send(Message::text(r#"{"t":"pong"}"#)).await.unwrap();
            }
            if wanted(&data) {
                return data;
            }
        }
    };
    timeout(Duration::from_secs(8), search).await.unwrap_or_else(|_| panic!("never received {what}"))
}

/// Nothing is bound: the game runs the functions named in the config.
#[tokio::test]
async fn panel_to_game_and_back() {
    panel_and_game("direct").await;
}

/// The same with the numbered buttons.
#[tokio::test]
async fn bound_buttons_reach_the_game() {
    panel_and_game("scs").await;
}

async fn panel_and_game(backend: &str) {
    let _ports = PORTS.lock().await;
    let direct = backend == "direct";
    // Run a copy, so the test has its own panel.toml.
    let temp = tempfile::tempdir().unwrap();
    let exe = temp.path().join("ets2-panel.exe");
    std::fs::copy(env!("CARGO_BIN_EXE_ets2-panel"), &exe).unwrap();
    let config = include_str!("../../panel.toml").replace("backend = \"direct\"", &format!("backend = \"{backend}\""));
    std::fs::write(temp.path().join("panel.toml"), config).unwrap();
    let (_server, server) = start(&mut Command::new(&exe));
    wait_for(&server, "http://localhost:25800");
    let (_game, game) = start(
        Command::new(env!("CARGO")).args(["run", "--locked", "-p", "ets2-panel-plugin", "--example", "fakegame", "--", "60"]),
    );
    wait_for(&game, "direct device ready");

    let connect = || async { connect_async("ws://127.0.0.1:25800/ws").await.unwrap().0 };
    let mut ws = connect().await;
    let config = receive(&mut ws, "config", |m| m["t"] == "config").await;

    // Invalid input must not break the connection.
    ws.send(Message::text("nonsense")).await.unwrap();
    send(&mut ws, "down", "no_such_button").await;

    // The page chooses its instrument cluster by this.
    let telemetry = receive(&mut ws, "telemetry", |m| m["t"] == "tele").await;
    assert_eq!((&telemetry["brand"], &telemetry["automatic"]), (&"scania".into(), &true.into()));
    // Quotes and backslashes in a name must not break the JSON.
    assert_eq!((&telemetry["model"], &telemetry["model_name"]), (&"vehicle.scania.s_2016".into(), &"XG+  480".into()));

    // Every button in the default config reaches the game, and the ones with a
    // state change it in the telemetry.
    let file: toml_edit::DocumentMut = std::fs::read_to_string(temp.path().join("panel.toml")).unwrap().parse().unwrap();
    let pages = file["page"].as_array_of_tables().unwrap();
    let mut tested = 0;
    for button in pages.iter().flat_map(|p| p["button"].as_array_of_tables().unwrap()) {
        let id = button["id"].as_str().unwrap();
        let number = button["button"].as_integer().unwrap();
        let state = button.get("state").map(|s| s.as_str().unwrap().to_owned());
        let function = button["game"].as_str().unwrap();
        let on = |m: &Value, key: &str| match &m[key] {
            Value::Bool(on) => *on,
            Value::Number(n) => n.as_f64() != Some(0.0),
            other => panic!("{key} is {other} in the telemetry"),
        };
        let before = match &state {
            Some(key) => on(&receive(&mut ws, "telemetry", |m| m["t"] == "tele").await, key),
            None => false,
        };
        send(&mut ws, "down", id).await;
        wait_for(&game, &format!("{} DOWN", if direct { function.into() } else { format!("Button {number:02}") }));
        if button.get("mode").is_some_and(|m| m.as_str() == Some("hold")) {
            send(&mut ws, "up", id).await;
        }
        wait_for(&game, &format!("{} up", if direct { function.into() } else { format!("Button {number:02}") }));
        if let Some(key) = &state {
            receive(&mut ws, &format!("{key} changing"), |m| m["t"] == "tele" && on(m, key) != before).await;
        }
        tested += 1;
    }
    let sent = config["pages"].as_array().unwrap().iter().map(|p| p["buttons"].as_array().unwrap().len()).sum::<usize>();
    assert_eq!(tested, sent);

    let held = if direct { "trailerbrake" } else { "Button 12" };
    let (held_down, held_up) = (format!("{held} DOWN"), format!("{held} up"));

    // A button held when the connection closes is released.
    send(&mut ws, "down", "trailer_brake").await;
    wait_for(&game, &held_down);
    drop(ws);
    wait_for(&game, &held_up);

    // The same when the phone goes silent without closing the connection.
    let mut ws = connect().await;
    send(&mut ws, "down", "trailer_brake").await;
    wait_for(&game, &held_down);
    let silent = Instant::now();
    tokio::task::spawn_blocking(move || {
        wait_for(&game, &held_up);
        game
    })
    .await
    .unwrap();
    assert!(silent.elapsed() < Duration::from_secs(7));
}

/// Off Windows these backends only log what they would press.
#[cfg(not(windows))]
#[tokio::test]
async fn keyboard_and_vjoy_are_chosen_in_the_config() {
    let _ports = PORTS.lock().await;
    let default = include_str!("../../panel.toml");
    let cases = [
        ("keyboard", "[keyboard] space down", "[keyboard] space up", Some("trailer_brake")),
        ("vjoy", "[vjoy] button 11 down", "[vjoy] button 11 up", None),
    ];
    for (backend, down, up, warned) in cases {
        let temp = tempfile::tempdir().unwrap();
        let exe = temp.path().join("ets2-panel");
        std::fs::copy(env!("CARGO_BIN_EXE_ets2-panel"), &exe).unwrap();
        let config = default.replace("backend = \"direct\"", &format!("backend = \"{backend}\""));
        std::fs::write(temp.path().join("panel.toml"), config).unwrap();

        let (_server, server) = start(&mut Command::new(&exe));
        if let Some(id) = warned {
            wait_for(&server, id);
        }
        wait_for(&server, "http://localhost:25800");
        let mut ws = connect_async("ws://127.0.0.1:25800/ws").await.unwrap().0;
        send(&mut ws, "down", "parking_brake").await;
        wait_for(&server, down);
        wait_for(&server, up);
    }
}

/// Sends a plain HTTP request; returns the status code and the body.
fn http(address: &str, method: &str, path: &str, headers: &[(&str, &str)], body: &str) -> (u16, String) {
    use std::io::{Read, Write};
    let mut stream = std::net::TcpStream::connect(address).unwrap();
    let headers: String = headers.iter().map(|(name, value)| format!("{name}: {value}\r\n")).collect();
    write!(stream, "{method} {path} HTTP/1.1\r\n{headers}Content-Length: {}\r\nConnection: close\r\n\r\n{body}", body.len())
        .unwrap();
    let mut answer = String::new();
    stream.read_to_string(&mut answer).unwrap();
    let (head, body) = answer.split_once("\r\n\r\n").unwrap();
    (head.split(' ').nth(1).unwrap().parse().unwrap(), body.into())
}

#[tokio::test]
async fn the_editor_changes_open_panels_and_is_only_for_this_pc() {
    let _ports = PORTS.lock().await;
    let temp = tempfile::tempdir().unwrap();
    let exe = temp.path().join("ets2-panel.exe");
    std::fs::copy(env!("CARGO_BIN_EXE_ets2-panel"), &exe).unwrap();
    let (_server, server) = start(&mut Command::new(&exe));
    wait_for(&server, "http://localhost:25800/edit");
    let mut ws = connect_async("ws://127.0.0.1:25800/ws").await.unwrap().0;
    receive(&mut ws, "config", |m| m["t"] == "config").await;

    let local = "127.0.0.1:25800";
    let host = ("Host", "localhost:25800");
    assert_eq!(http(local, "GET", "/edit", &[host], "").0, 200);
    let (status, layout) = http(local, "GET", "/edit/layout", &[host], "");
    assert_eq!(status, 200);
    let mut pages = serde_json::from_str::<Value>(&layout).unwrap()["pages"].clone();

    // A rejected change reaches neither the file nor the panel.
    let file = || std::fs::read_to_string(temp.path().join("panel.toml")).unwrap();
    let before = file();
    let mut wrong = pages.clone();
    wrong[0]["buttons"][0]["button"] = 999.into();
    let (status, error) = http(local, "PUT", "/edit/layout", &[host], &wrong.to_string());
    assert!(status == 400 && error.contains("999"), "{status} {error}");

    pages[4]["title"] = "My tab".into();
    let change = pages.to_string();
    // Another website, and a website whose name points to this PC.
    let other_site = [host, ("Origin", "http://example.com")];
    assert_eq!(http(local, "PUT", "/edit/layout", &other_site, &change).0, 403);
    let rebound = [("Host", "example.com:25800"), ("Origin", "http://example.com:25800")];
    assert_eq!(http(local, "PUT", "/edit/layout", &rebound, &change).0, 403);
    // Another device, as far as one PC can imitate that: through its LAN address.
    let route = std::net::UdpSocket::bind("0.0.0.0:0").unwrap();
    if route.connect("8.8.8.8:80").is_ok() {
        let lan = format!("{}:25800", route.local_addr().unwrap().ip());
        assert_eq!(http(&lan, "GET", "/edit", &[("Host", &lan)], "").0, 403);
        assert_eq!(http(&lan, "PUT", "/edit/layout", &[host], &change).0, 403);
        assert_eq!(http(&lan, "GET", "/", &[("Host", &lan)], "").0, 200);
    }
    assert_eq!(file(), before);

    assert_eq!(http(local, "PUT", "/edit/layout", &[host], &change), (200, String::new()));
    let config = receive(&mut ws, "the new config", |m| m["t"] == "config").await;
    assert_eq!(config["pages"][4]["title"], "My tab");
    assert_eq!(file(), before.replace("title = \"Vehicle\"", "title = \"My tab\""));
}

/// A slider reaches the game in every way a pedal must also be let go of.
#[tokio::test]
async fn sliders_move_the_game_and_never_stay_pressed() {
    let _ports = PORTS.lock().await;
    for (backend, axis) in [("direct", "aforward"), ("scs", "Axis 2")] {
        let temp = tempfile::tempdir().unwrap();
        let exe = temp.path().join("ets2-panel.exe");
        std::fs::copy(env!("CARGO_BIN_EXE_ets2-panel"), &exe).unwrap();
        let config = format!(
            "backend = \"{backend}\"\n[[page]]\ntitle = \"P\"\nlayout = \"grid\"\n\
             [[page.button]]\nid = \"gas\"\nlabel = \"Gas\"\ngame = \"aforward\"\naxis = 2\nmode = \"lever\"\n"
        );
        std::fs::write(temp.path().join("panel.toml"), config).unwrap();
        let (server_process, server) = start(&mut Command::new(&exe));
        wait_for(&server, "http://localhost:25800");
        let (_game, game) = start(Command::new(env!("CARGO")).args([
            "run", "--locked", "-p", "ets2-panel-plugin", "--example", "fakegame", "--", "40",
        ]));
        wait_for(&game, "trailer brake device ready");
        let at = |value: &str| format!("[game] {axis} = {value}");
        let set = |value: f32| Message::text(serde_json::json!({ "t": "set", "id": "gas", "value": value }).to_string());

        let mut ws = connect_async("ws://127.0.0.1:25800/ws").await.unwrap().0;
        ws.send(set(0.25)).await.unwrap();
        wait_for(&game, &at("0.25"));
        // Held still for longer than the plugin's timeout, it keeps its value.
        tokio::time::sleep(Duration::from_millis(1500)).await;
        assert!(game.try_iter().all(|line| !line.contains(axis)));
        ws.send(set(0.0)).await.unwrap();
        wait_for(&game, &at("0.00"));

        // The phone disconnects.
        ws.send(set(1.0)).await.unwrap();
        wait_for(&game, &at("1.00"));
        drop(ws);
        wait_for(&game, &at("0.00"));

        // The server dies without a chance to clean up.
        let mut ws = connect_async("ws://127.0.0.1:25800/ws").await.unwrap().0;
        ws.send(set(0.5)).await.unwrap();
        wait_for(&game, &at("0.50"));
        drop(server_process);
        wait_for(&game, &at("0.00"));
    }
}

/// How the Android app finds the PC.
#[tokio::test]
async fn answers_the_app_looking_for_a_pc() {
    let _ports = PORTS.lock().await;
    let temp = tempfile::tempdir().unwrap();
    let exe = temp.path().join("ets2-panel.exe");
    std::fs::copy(env!("CARGO_BIN_EXE_ets2-panel"), &exe).unwrap();
    let (_server, server) = start(Command::new(&exe).env("COMPUTERNAME", "MY-PC"));
    wait_for(&server, "http://localhost:25800");
    let socket = tokio::net::UdpSocket::bind("127.0.0.1:0").await.unwrap();
    for question in ["something else", "ets2-panel?"] {
        socket.send_to(question.as_bytes(), "127.0.0.1:25800").await.unwrap();
    }
    let mut answer = [0; 64];
    let length = timeout(Duration::from_secs(5), socket.recv(&mut answer)).await.unwrap().unwrap();
    assert_eq!(&answer[..length], b"ets2-panel 25800 MY-PC");
}
