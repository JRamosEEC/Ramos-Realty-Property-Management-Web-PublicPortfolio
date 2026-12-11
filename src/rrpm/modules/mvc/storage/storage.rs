pub trait StorageAdapter { /* Keep Around As An Idea For Now */
}

#[derive(Clone)]
pub struct SqlStorage {
    connection: sqlx::MySqlPool
}
impl SqlStorage { /* Stick With A Straight Sql Implementation For Now & Abstract Later */
    pub async fn new() -> Result<Self, sqlx::Error> {
        return Ok(SqlStorage {
            connection: sqlx::mysql::MySqlPoolOptions::new().max_connections(10).connect_with(
                sqlx::mysql::MySqlConnectOptions::new()
                    .host(&std::env::var("DB_HOST").expect("DB_HOST must be set"))
                    .port(std::env::var("DB_PORT").expect("DB_PORT must be set").parse::<u16>().expect("PORT must be a valid port"))
                    .username(&std::env::var("DB_USER").expect("DB_USER must be set"))
                    .password(&std::env::var("DB_PASS").expect("DB_PASS must be set"))
                    .database("RRPM_DB")
            ).await?
        });
    }

    pub async fn fetch_optional<'q>(&self, mut query_builder: sqlx::QueryBuilder<sqlx::MySql>) -> Result<Option<sqlx::mysql::MySqlRow>, sqlx::Error> {
        return query_builder.build().fetch_optional(&self.connection).await;
    }

    pub async fn fetch_sql<'q>(&self, mut query_builder: sqlx::QueryBuilder<sqlx::MySql>) -> Result<Vec<sqlx::mysql::MySqlRow>, sqlx::Error> {
        return query_builder.build().fetch_all(&self.connection).await;
    }

    pub async fn execute_sql<'q>(&self, mut query_builder: sqlx::QueryBuilder<sqlx::MySql>) -> Result<sqlx::mysql::MySqlQueryResult, sqlx::Error> {
        return query_builder.build().execute(&self.connection).await;
    }
}
impl StorageAdapter for SqlStorage {
}
