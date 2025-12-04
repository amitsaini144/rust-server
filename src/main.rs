use dotenvy::dotenv;
use rusting::server;
use std::env;

mod db;

fn main() {
    dotenv().ok();

    let database_url = env::var("DATABASE_URL").expect("Database URL not found");

    let server_addr = env::var("BIND_ADDRESS").expect("Server address not found");

    server::run_server(&server_addr);
}
