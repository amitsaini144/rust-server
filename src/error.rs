use thiserror::Error;

#[derive(Debug, Error)]
pub enum AuthError {
    #[error("User exists")]
    UserExists,
    #[error("Invalid credentials")]
    InvalidCredials,
}
