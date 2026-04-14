use serde::{Deserialize, Serialize};
use sqlx::postgres::PgPool;

use crate::error::Error;

#[derive(sqlx::FromRow, PartialEq, Eq, Clone, Debug, Deserialize, Serialize)]
#[allow(dead_code)]
pub(crate) struct Thread {
    pub(crate) id: i32,
    pub(crate) name: String,
    pub(crate) email: String,
    pub(crate) subject: String,
    pub(crate) comment: String,
}

impl Thread {
    #[allow(dead_code)]
    pub async fn create(
        pool: &PgPool,
        name: &str,
        email: &str,
        subject: &str,
        comment: &str,
    ) -> Result<Thread, Error> {
        let sql = r#"
        INSERT INTO threads (name, email, subject, comment)
        VALUES ($1, $2, $3, $4)
        RETURNING id
        "#;

        let res = sqlx::query_as(sql)
            .bind(name)
            .bind(email)
            .bind(subject)
            .bind(comment)
            .fetch_one(pool)
            .await;
        let row: (i32,) = res.map_err(Error::Db)?;

        let thread = Thread {
            id: row.0,
            name: name.into(),
            email: email.into(),
            subject: subject.into(),
            comment: comment.into(),
        };

        Ok(thread)
    }

    #[allow(dead_code)]
    pub async fn get(pool: &PgPool, id: i32) -> Result<Option<Thread>, Error> {
        let sql = r#"
            SELECT id, name, email, subject, comment
            FROM threads
            WHERE id = $1
            "#;

        let res = sqlx::query_as(sql).bind(id).fetch_optional(pool).await;

        res.map_err(Error::Db)
    }
}

#[cfg(test)]
mod test {
    use crate::{config, db, error::Error};

    #[tokio::test]
    async fn test_insert_and_get() -> Result<(), Error> {
        let config = config::Config::load()?;

        let res = sqlx::postgres::PgPoolOptions::new()
            .max_connections(5)
            .connect_with(config.database.cx_opts)
            .await;
        let pool = res.map_err(Error::Startup)?;

        let thread = db::thread::Thread {
            id: 0,
            name: "Test Name".into(),
            email: "test@example.com".into(),
            subject: "Test Subject".into(),
            comment: "Test Comment".into(),
        };

        // Example: Create a new thread
        let new_thread = db::thread::Thread::create(
            &pool,
            &thread.name,
            &thread.email,
            &thread.subject,
            &thread.comment,
        )
        .await?;

        tracing::info!("Created thread: {:?}", new_thread);

        // Example: Retrieve the thread by ID
        let res = db::thread::Thread::get(&pool, new_thread.id).await?;

        let found = res.expect("Thread not found!");
        tracing::info!("Fetched thread: {:?}", found);

        let thread = db::thread::Thread {
            id: found.id,
            ..thread
        };

        assert_eq!(thread, found);

        Ok(())
    }
}
