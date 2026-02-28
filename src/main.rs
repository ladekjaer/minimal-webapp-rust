use std::env;
use axum::Router;
use axum::routing::get;
use sqlx::types::chrono::{DateTime, Utc};

#[tokio::main]
async fn main() {
    let database_url = env::var("DATABASE_URL").expect("Environment variable 'DATABASE_URL' must be set");
    let db_pool = sqlx::PgPool::connect(&database_url).await.unwrap();

    let start_time: DateTime<Utc> = sqlx::query_scalar("SELECT NOW();").fetch_one(&db_pool).await.unwrap();

    let greeting = format!("Hello, world! This webserver started at {:?}", start_time);

    let port = env::var("PORT").expect("Environment variable 'PORT' must be set");
    let addr = format!("0.0.0.0:{}", port);

    let app = Router::new().route("/", get(|| async {greeting}));
    let listener = tokio::net::TcpListener::bind(addr).await.unwrap();
    axum::serve(listener, app).await.unwrap();
}
