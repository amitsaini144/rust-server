use std::collections::HashMap;




pub struct SigupRequest {
    pub username: String,
    pub password: String
}


pub struct LoginRequest {
    pub username: String,
    pub password: String
}

pub struct AppStore {
    pub users: HashMap<String, String>
}