use crate::auth::{login_user, register_user};
use rouille::{Request, Response, router};
use std::sync::{Arc, Mutex};

pub fn run_server(addr: &str) {
    let state = Arc::new(Mutex::new(crate::models::AppStore::default()));

    rouille::start_server(addr, move |request| {
        router!(request,
            (POST)  (/signup) => {
                let state = state.clone();
                handle_signup(request, state)
            },

            (POST)  (/login) => {
                let state = state.clone();
                handle_login(request, state)
            },

            _ => Response::empty_404()
        )
    })
}

fn handle_signup(
    request: &Request,
    state: std::sync::Arc<std::sync::Mutex<crate::models::AppStore>>,
) -> Response {
    let body = match rouille::input::json_input(request) {
        Ok(b) => b,
        Err(_) => return Response::text("invalid json").with_status_code(400),
    };

    match register_user(&body, &mut state.lock().unwrap()) {
        Ok(_) => Response::text("ok").with_status_code(200),
        Err(e) => Response::text(format!("Error {}", e)).with_status_code(400),
    }
}

fn handle_login(
    request: &Request,
    state: std::sync::Arc<std::sync::Mutex<crate::models::AppStore>>,
) -> Response {
    let body = match rouille::input::json_input(request) {
        Ok(b) => b,
        Err(_) => return Response::text("invalid json").with_status_code(400),
    };

    match login_user(&body, &mut state.lock().unwrap()) {
        Ok(_) => Response::text("ok").with_status_code(200),
        Err(e) => Response::text(format!("Error {}", e)).with_status_code(400),
    }
}
