// Tell Rust about the 4 other files we created in `src/`.
mod error;
mod model;
mod rules;
mod store;

// `Read` lets us read the text body sent by the browser in POST requests.
// use std::io::Read;
use model::ExpiryRule;
use store::NoteStore;
use tiny_http::{Header, Method, Response, Server};

const HTML: &str = include_str!("../index.html");


// Bakes `index.html` (from your root Float folder) directly into our app.
fn main(){
    // Start our local web server on port 8080.
    let port = std::env::var("PORT").unwrap_or_else(|_| "8080".to_string());
    let addr = format!("0.0.0.0:{}", port);
    let server = Server::http(&addr).expect("Failed to start server");
    let mut store = NoteStore::new();

    println!("Float is running! Open http:127.0.0.1:8080 in your browser.");

    // Loop forever, waiting for the browser to send requests one by one.
    for mut request in server.incoming_requests() {
        let method = request.method().clone();
        let url = request.url().to_string();

        // If the browser asks for the homepage, send our HTML file.
        if method == Method::Get && (url == "/" || url.starts_with("/?")) {
            let header = Header::from_bytes(&b"Content-Type"[..], &b"text/html; charset=utf-8"[..]).unwrap();
            let _ = request.respond(Response::from_string(HTML).with_header(header));
            continue;
        } 

        // Read any text body sent by the browser (used by POST requests).
        let mut body = String::new();
        let _= request.as_reader().read_to_string(&mut body);

        // Pass the request to our helper function and send back the status + text.
        let (status, reply) = handle_api(&mut store, &method, &url, &body);
        let _ = request.respond(Response::from_string(reply).with_status_code(status));
    }
}

// Routes API requests to `NoteStore` and returns `(http_status_code, reply_text)`.
fn handle_api(store: &mut NoteStore, method: &Method, url: &str, body: &str) -> (u16, String) {
    match(method, url) {
        // Keep-awake endpoint for Render + UptimeRobot/cron-job.org
        (&Method::Get, "/health") => (200, "ok".to_string()),

        // // 1. Return all active notes as lines of `id|status_label`.
        // (&Method::Get, "/notes") => {
        //     let lines: Vec<String> = store
        //         .list_active()
        //         .into_iter()
        //         .map(|(id, label)| format!("{}|{}", id, label))
        //         .collect();
        //     (200, lines.join("\n"))
        // }

        // Create a note and return its secret code
        (&Method::Post, "/notes") => {
            let parts: Vec<&str> = body.splitn(3, '|').collect();
            if parts.len() < 3 {
                return (400, "Invalid request format.".to_string());
            }

            let rule = match parts[0] {
                "views" => ExpiryRule::Views(parts[1].parse().unwrap_or(0)),
                "seconds" => ExpiryRule::Seconds(parts[1].parse().unwrap_or(0)),
                _ => return (400, "Unknown expiry rule.".to_string()),
            };

            match store.add(parts[2].to_string(), rule) {
                Ok(id) => (200, id.to_string()),
                Err(e) => (400, e.to_string()),
            }
        }

        // Open a note by its secret code (e.g., `/open/a7k2m9p4x1`)
        (&Method::Post, path) if path.starts_with("/open/") => {
            let id = path.strip_prefix("/open/").unwrap_or("");
            match store.open(id) {
                Ok((text, label)) => (200, format!("{}|{}", label, text)),
                Err(e) => (404, e.to_string()),
            }
        }

        // Anything else gets a standard 404.
        _=> (404, "Route not found.".to_string()),
    }
}