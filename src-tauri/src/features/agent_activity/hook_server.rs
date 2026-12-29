use super::event_reader::read_agent_event;
use super::session_store::SessionStore;
use std::sync::Arc;
use std::thread;
use tauri::{AppHandle, Emitter};
use tiny_http::{Header, Method, Response, Server, StatusCode};

pub fn start_hook_server(port: u16, store: Arc<SessionStore>, app: AppHandle) {
    thread::spawn(move || {
        let address = format!("127.0.0.1:{port}");
        let server = match Server::http(&address) {
            Ok(server) => server,
            Err(err) => {
                eprintln!("[pulse-island] hook server gagal: {err}");
                return;
            }
        };
        for mut request in server.incoming_requests() {
            if request.method() != &Method::Post || request.url() != "/agent-event" {
                let _ = request.respond(Response::empty(StatusCode(404)));
                continue;
            }
            let mut body = String::new();
            if request.as_reader().read_to_string(&mut body).is_err() {
                let _ = request.respond(json_response(400, "{\"ok\":false}"));
                continue;
            }
            match serde_json::from_str::<serde_json::Value>(&body)
                .map_err(|err| err.to_string())
                .and_then(|value| read_agent_event(&value).map_err(|err| err.message))
            {
                Ok(event) => {
                    store.apply(event);
                    let _ = app.emit("agents-changed", ());
                    let _ = request.respond(json_response(200, "{\"ok\":true}"));
                }
                Err(_) => {
                    let _ = request.respond(json_response(400, "{\"ok\":false}"));
                }
            }
        }
    });
}

fn json_response(status: u16, body: &str) -> Response<std::io::Cursor<Vec<u8>>> {
    let mut response = Response::from_string(body).with_status_code(StatusCode(status));
    if let Ok(header) = Header::from_bytes(&b"Content-Type"[..], &b"application/json"[..]) {
        response.add_header(header);
    }
    response
}
