use crate::error::AuthError;
use crate::models::{AppStore, LoginRequest, SignupRequest};
use argon2::{
    Argon2,
    password_hash::{PasswordHash, PasswordHasher, PasswordVerifier, SaltString, rand_core::OsRng},
};

pub fn register_user(req: &SignupRequest, state: &mut AppStore) -> Result<(), AuthError> {
    if state.users.contains_key(&req.username) {
        return Err(AuthError::UserExists);
    }

    let salt = SaltString::generate(&mut OsRng);
    let argon2 = Argon2::default();
    let hashed_password = argon2
        .hash_password(req.password.as_bytes(), &salt)
        .unwrap()
        .to_string();
    state.users.insert(req.username.clone(), hashed_password);
    Ok(())
}

pub fn login_user(req: &LoginRequest, state: &AppStore) -> Result<String, AuthError> {
    let stored = state
        .users
        .get(&req.username)
        .ok_or(AuthError::InvalidCredials)?;
    let parsed = PasswordHash::new(stored).map_err(|_| AuthError::InvalidCredials)?;

    Argon2::default()
        .verify_password(req.password.as_bytes(), &parsed)
        .map_err(|_| AuthError::InvalidCredials)?;
    Ok("Token".to_string())
}
