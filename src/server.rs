use rouille::{Request, Response, router};
use std::io;

pub fn run_server(addr: &str) {
    println!("Server running on http://{}", addr);

    rouille::start_server(addr, move |request| {
        rouille::log(request, io::stdout(), || {
            router!(request,
                (POST)  (/signup) => {
                    Response::text("Signup")
                },

                (POST)  (/login) => {
                    Response::text("login")
                },

                _ => Response::empty_404()
            )
        })
    })
}
