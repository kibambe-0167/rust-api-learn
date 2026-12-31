//
// connecting to db
// pool re-uses connections
// connecting for each request is expensive

use sqlx::{MySqlPool, mysql::MySqlPoolOptions};

pub async fn create_pool(database_url: &str) -> Result<MySqlPool, sqlx::Error> {
    let pool = MySqlPoolOptions::new()
        .max_connections(10)
        .connect(database_url)
        .await?;

    //
    // wants to automatically run migrations after
    // connection pool is created - optional
    // embeds sql scripts from local migrations folder
    // sqlx::migrate!("./migrations").run(&pool).await?;
    // print!("Db migrations applied");

    Ok(pool)
}
