use diesel::pg::PgConnection;
use diesel::r2d2::{self, ConnectionManager};


pub type DbPool = r2d2::Pool<ConnectionManager<PgConnection>>;
pub type DbConn = r2d2::PooledConnection<ConnectionManager<PgConnection>>;


pub fn create_pool() {

    
    
    
}