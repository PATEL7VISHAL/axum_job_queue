#![allow(unused)]

use std::{fmt::format, sync::LazyLock};

use axum::routing::connect;
use job_queue::{
    config::{DatabaseSettings, get_config},
    models::{DbBmc, users::User},
    startup::build_app,
    store::Store,
    telemetry::{get_subscriber, init_subscriber},
};
use serde::{Deserialize, Serialize};
use sqlx::postgres::PgConnectOptions;
use sqlx::{
    Connection, Executor, PgConnection, PgPool, database,
    postgres::PgQueryResult,
    types::{chrono::DateTime, time::OffsetDateTime},
};
use uuid::Uuid;
pub mod fake_utils;

pub type Result<T> = core::result::Result<T, Box<dyn std::error::Error>>;

static TRACING: LazyLock<()> = LazyLock::new(|| {
    let subscriber_name = "test".into();
    let default_fliter_level = "debug".into();
    if std::env::var("TEST_LOG").is_ok() {
        let subscriber = get_subscriber(subscriber_name, default_fliter_level, std::io::stdout);
        init_subscriber(subscriber);
    } else {
        let subscriber = get_subscriber(subscriber_name, default_fliter_level, std::io::sink);
        init_subscriber(subscriber);
    }
});

async fn get_maintance_settings(port: u16, host: String) -> PgConnection {
    let maintenance_settings: DatabaseSettings = {
        DatabaseSettings {
            database_name: "postgres".into(),
            username: "postgres".into(),
            password: std::env::var("POSTGRES_DEV_USER_PWD")
                .unwrap_or("postgres".into())
                .into(),
            port,
            host,
            require_ssl: false,
        }
    };

    let mut connection = PgConnection::connect_with(&maintenance_settings.get_connection_options())
        .await
        .expect("failed to connect with postgres");

    connection
}

async fn config_database(config: DatabaseSettings) -> PgPool {
    let mut connection = get_maintance_settings(config.port, config.host.clone()).await;

    connection
        .execute(
            format!(
                r#"CREATE DATABASE "{}" OWNER {};"#,
                config.database_name, config.username
            )
            .as_str(),
        )
        .await
        .expect("FAILED TO CREATE DATABASE FOR TESTING");

    let connection_pool = PgPool::connect_with(config.get_connection_options())
        .await
        .expect("FAILED TO CONNECT DATABASE");

    //NOTE: migration
    sqlx::migrate!("./migrations")
        .run(&connection_pool)
        .await
        .expect("FAILED TO PERFORM MIGRATION OF DATABASE");
    connection_pool
}

const TEST_USER_PWD: &str = "test";
async fn create_test_user(pool: &PgPool) -> Result<User> {
    let password_hash = job_queue::crypt::pwd::hash_password(TEST_USER_PWD.to_string())
        .await
        .map_err(|e| format!("FAILED TO HASH PASSWORD FOR TEST USER: {:?}", e))?;
    let (id, created_at, email) = sqlb::insert()
        .table(User::TABLE)
        .data(vec![
            ("name", "test_user").into(),
            ("email", "test@example.com").into(),
            ("password_hash", &password_hash).into(),
        ])
        .returning(&["id", "created_at", "email"])
        .fetch_one::<_, (Uuid, OffsetDateTime, String)>(pool)
        .await?;
    return Ok(User {
        id,
        email,
        created_at,
        password_hash,
    });
}

pub struct TestApp {
    pub address: String,
    pub port: u16,
    db_pool: PgPool,
    db_port: u16,
    server_shutdown_sender: Option<tokio::sync::oneshot::Sender<()>>,
    pub user: User,
    pub user_pwd: &'static str,
}

impl<'a> TestApp {
    pub fn get_full_url(&self, req: &str) -> String {
        format!("{}:{}{}", self.address, self.port, req)
    }
    pub fn get_pool(&self) -> &PgPool {
        &self.db_pool
    }
    pub fn get_store(&'a self) -> Store<'a> {
        Store::new(&self.db_pool)
    }

    pub async fn user_login(&self, client: &reqwest::Client) -> Result<reqwest::Response> {
        let login_url = self.get_full_url("/auth/login");
        let login_body = serde_json::json!({
            "email": self.user.email,
            "password": self.user_pwd
        });
        let response = client
            .post(login_url)
            .json(&login_body)
            .send()
            .await
            .map_err(|e| format!("FAILED TO SEND LOGIN REQUEST: {:?}", e))?;
        assert!(
            response.status().is_success(),
            "FAILED TO LOGIN USER: {:?}",
            response.text().await
        );
        Ok(response)
    }

    pub async fn cleanup(self) -> Result<()> {
        self.db_pool.close().await;

        let connection_options = self.db_pool.connect_options();
        let host = connection_options.get_host().to_string();
        let database_name = connection_options.get_database().unwrap().to_string();
        let mut maintance_connection = get_maintance_settings(self.db_port, host).await;
        maintance_connection
            .execute(format!(r#"DROP DATABASE IF EXISTS "{}" (FORCE);"#, database_name).as_str())
            .await
            .expect("FAILED TO RELEASE TMP TESTING DATABASE");

        Ok(())
    }
}

impl Drop for TestApp {
    fn drop(&mut self) {
        if let Some(sender) = self.server_shutdown_sender.take() {
            sender.send(()).expect("failed to send shutdown single")
        }
    }
}

pub async fn test_app() -> TestApp {
    LazyLock::force(&TRACING);
    let config = {
        let mut c = get_config().expect("FAILED TO GET COFNIG");
        c.application.port = 0;
        c.database.database_name = format!("_test_job_queue{}", uuid::Uuid::new_v4());
        c
    };

    let db_port = config.database.port;
    let db_pool = config_database(config.database.clone()).await;
    let address = config.application.base_url.clone();
    let (shutdown_sx, shutdown_rx) = tokio::sync::oneshot::channel::<()>();

    let test_user = create_test_user(&db_pool)
        .await
        .expect("FAILED TO CREATE TEST USER");
    let app = build_app(config).await.expect("FAILED TO BUILD THE SERVER");
    let test_app = TestApp {
        address,
        port: app.port(),
        server_shutdown_sender: Some(shutdown_sx),
        db_pool,
        db_port,
        user: test_user,
        user_pwd: TEST_USER_PWD,
    };

    let _ = tokio::spawn(app.run_with_graceful_shutdown(shutdown_rx));
    test_app
}
