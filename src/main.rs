use rusting::server;
use std::env;
use dotenvy::dotenv;

fn main() {

    dotenv().ok();

    let server_addr = env::var("BIND_ADDRESS").expect("Server address not found");

    server::run_server(&server_addr);
}
