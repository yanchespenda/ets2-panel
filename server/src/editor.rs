//! The layout editor at `/edit`.
//!
//! Only for the PC the server runs on. The panel has no password, and whoever
//! can change the buttons can, with the keyboard backend, type anything here.

use crate::config::{self, Page};
use crate::functions::{AXES, FUNCTIONS};
use crate::server::{same_origin, App};
use axum::extract::{ConnectInfo, Request, State};
use axum::http::{header, StatusCode};
use axum::middleware::{self, Next};
use axum::response::{Html, IntoResponse, Response};
use axum::routing::get;
use axum::Router;
use serde::Serialize;
use std::net::SocketAddr;
use std::sync::Arc;

#[derive(Serialize)]
struct Layout {
    pages: Vec<Page>,
    /// The built-in pages, to restore from.
    defaults: Vec<Page>,
    functions: &'static [&'static str],
    axes: &'static [&'static str],
    on_off_keys: &'static [&'static str],
    number_keys: &'static [&'static str],
}

pub fn routes() -> Router<Arc<App>> {
    Router::new()
        .route("/edit", get(|| async { Html(include_str!("edit.html")) }))
        .route("/edit/layout", get(layout).put(save))
        .route_layer(middleware::from_fn(this_pc_only))
}

async fn this_pc_only(ConnectInfo(peer): ConnectInfo<SocketAddr>, request: Request, next: Next) -> Response {
    let host = request.headers().get(header::HOST).and_then(|h| h.to_str().ok()).unwrap_or_default();
    // The name matters too: a website can make its own name point to this PC.
    let local_name = ["localhost", "127.0.0.1"].contains(&host.split(':').next().unwrap_or_default());
    if peer.ip().is_loopback() && local_name && same_origin(request.headers()) {
        next.run(request).await
    } else {
        let text = "The editor only opens on the PC that runs ets2-panel, at http://localhost";
        (StatusCode::FORBIDDEN, text).into_response()
    }
}

/// Read from the file, so changes made by hand are not lost.
async fn layout(State(app): State<Arc<App>>) -> Response {
    let layout = config::load(&app.config_path).and_then(|config| {
        let layout = Layout {
            pages: config.pages,
            defaults: config::parse(config::DEFAULT)?.pages,
            functions: FUNCTIONS,
            axes: AXES,
            on_off_keys: config::ON_OFF_KEYS,
            number_keys: config::NUMBER_KEYS,
        };
        serde_json::to_string(&layout).map_err(|e| e.to_string())
    });
    match layout {
        Ok(json) => ([(header::CONTENT_TYPE, "application/json")], json).into_response(),
        Err(error) => (StatusCode::INTERNAL_SERVER_ERROR, error).into_response(),
    }
}

/// Answers with a warning, or nothing, once the new pages are in use.
async fn save(State(app): State<Arc<App>>, body: String) -> Response {
    let saved = serde_json::from_str::<Vec<Page>>(&body)
        .map_err(|e| e.to_string())
        .and_then(|pages| config::save_pages(&app.config_path, &pages));
    match saved {
        Ok(config) => {
            let warning = config.missing_fields().unwrap_or_default();
            app.pages.send_replace(Arc::new(config.pages));
            warning.into_response()
        }
        Err(error) => (StatusCode::BAD_REQUEST, error).into_response(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn everything_has_a_name_in_the_editor() {
        let page = include_str!("edit.html");
        for name in FUNCTIONS.iter().chain(AXES).chain(config::ON_OFF_KEYS).chain(config::NUMBER_KEYS) {
            assert!(page.contains(&format!("    {name}: '")), "{name} has no description in edit.html");
        }
    }
}
