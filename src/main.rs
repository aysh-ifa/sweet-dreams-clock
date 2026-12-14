use axum::{
    Router,
    http::{HeaderName, header},
    response::{Html, IntoResponse},
    routing::get,
};
use chrono::Local;
use tokio::net::TcpListener;
use tower_http::services::ServeDir;

async fn home() -> Html<String> {
    let html = std::fs::read_to_string("templates/index.html").expect("Cannot read index.html");

    Html(html)
}

async fn clock() -> Html<String> {
    let now = Local::now();

    let hour = now.format("%H").to_string();
    let minute = now.format("%M").to_string();
    let second = now.format("%S").to_string();

    let html = format!(
        r#"
        <div class="time-group">
            <span class="digit">{}</span>
            <span class="digit">{}</span>
        </div>
        <span class="separator">:</span>
        <div class="time-group">
            <span class="digit">{}</span>
            <span class="digit">{}</span>
        </div>
        <span class="separator" >:</span>
        <div class="time-group">
            <span class="digit">{}</span>
            <span class="digit">{}</span>
        </div>
        "#,
        &hour[0..1],
        &hour[1..2],
        &minute[0..1],
        &minute[1..2],
        &second[0..1],
        &second[1..2],
    );

    Html(html)
}

async fn service_worker() -> impl IntoResponse {
    (
        [
            (header::CONTENT_TYPE, "application/javascript"),
            (HeaderName::from_static("service-worker-allowed"), "/"),
        ],
        include_str!("../static/service-worker.js"),
    )
}

#[tokio::main]
async fn main() {
    let app = Router::new()
        .route("/", get(home))
        .route("/clock", get(clock))
        .route("/service-worker.js", get(service_worker))
        .nest_service("/static", ServeDir::new("static"));

    let port = std::env::var("PORT").unwrap_or_else(|_| "3000".to_string());

    let address = format!("0.0.0.0:{}", port);

    let listener = TcpListener::bind(address).await.unwrap();

    println!("Server running on port {}", port);

    axum::serve(listener, app).await.unwrap();
}
