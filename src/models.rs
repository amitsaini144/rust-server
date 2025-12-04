use serde::Deserialize;
use std::collections::HashMap;

#[derive(Deserialize)]
pub struct SignupRequest {
    pub username: String,
    pub password: String,
}

#[derive(Deserialize)]
pub struct LoginRequest {
    pub username: String,
    pub password: String,
}
#[derive(Default)]
pub struct AppStore {
    pub users: HashMap<String, String>,
}
