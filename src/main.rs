use axum::{
    Json, Router,
    extract::State,
    response::IntoResponse,
    routing::{delete, get, post, put},
};
use core::error;
use serde::{Deserialize, Serialize};
use std::sync::{Arc, Mutex};
use tokio::net::TcpListener;

async fn hello_world() -> &'static str {
    "Hello World"
}

async fn get_greet() -> &'static str {
    "Wasssupp??"
}

#[derive(Debug, Deserialize, Clone, Serialize)]
struct User {
    id: u32,
    username: String,
    email: String,
}

#[derive(Debug, Deserialize)]
struct UpdatedUser {
    username: Option<String>,
}

type Db = Arc<Mutex<Vec<User>>>;

async fn get_db_record(State(db): State<Db>) -> Json<serde_json::Value> {
    let users = db.lock().unwrap();

    Json(serde_json::json!({
        "users": *users
    }))
}

async fn create_user(State(db): State<Db>, Json(payload): Json<User>) -> impl IntoResponse {
    let mut users = db.lock().unwrap();
    users.push(payload.clone());
    Json(serde_json::json!({
        "message": "User created",
        "id": payload.id,
        "username": payload.username,
        "email": payload.email,
    }))
}

async fn delete_user(
    axum::extract::Path(id): axum::extract::Path<u32>,
    State(db): State<Db>,
) -> impl IntoResponse {
    let mut users = db.lock().unwrap();

    for i in 0..users.len() {
        if users[i].id == id {
            users.remove(i);
            return Json(serde_json::json!({
                "message": format!("User with id {} deleted", id)
            }));
        }
    }
    Json(serde_json::json!({
        "error": format!("User with id {} not found", id)
    }))
}

async fn update_user(
    axum::extract::Path(id): axum::extract::Path<u32>,
    State(db): State<Db>,
    Json(payload): Json<UpdatedUser>,
) -> impl IntoResponse {
    let mut users = db.lock().unwrap();

    for user in users.iter_mut() {
        if user.id == id {
            if let Some(newname) = payload.username {
                user.username = newname;
                return Json(serde_json::json!({
                    "message": format!("User updated"),
                    "id": id,
                    "username": user.username,
                }));
            } else {
                return Json(serde_json::json!({
                    "error": "No new username provided"
                }));
            }
        }
    }
    Json(serde_json::json!({
        "error": format!("User with id {} not found", id)
    }))
}

fn new_router(db: Db) -> Router {
    Router::new()
        .route("/", get(hello_world))
        .route("/slang", get(get_greet))
        .route("/create-user", post(create_user))
        .route("/update-user/:id", put(update_user))
        .route("/all-db-users", get(get_db_record))
        .route("/delete-user/:id", delete(delete_user))
        .with_state(db)
}

#[tokio::main]
async fn main() {
    let db: Db = Arc::new(Mutex::new(vec![
        User {
            id: 1,
            username: "alice".into(),
            email: "alice@example.com".into(),
        },
        User {
            id: 2,
            username: "bob".into(),
            email: "bob@example.com".into(),
        },
    ]));

    let app = new_router(db);
    let listener = TcpListener::bind("0.0.0.0:3000").await.unwrap();
    println!("The server is run over http://localhost:3000");
    axum::serve(listener, app).await.unwrap();
}
