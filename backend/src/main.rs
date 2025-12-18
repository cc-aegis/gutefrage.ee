#![allow(unexpected_cfgs)] // tarpaulin

mod auth;
#[cfg(not(tarpaulin_include))]
mod entities;
mod minio;
mod prometheus;
mod routes;
mod setup;
mod socket;

use crate::minio::Minio;
use crate::prometheus::fairings::PrometheusFairing;
use crate::prometheus::metrics::PrometheusMetrics;
use crate::routes::change_password::change_password;
use crate::routes::change_thought_visibility::change_thought_visibility;
use crate::routes::get_thought_by_id::get_thought_by_id;
use crate::routes::get_thoughts::get_thoughts;
use crate::routes::login::login;
use crate::routes::me::me;
use crate::routes::metrics::metrics;
use crate::routes::post_thought::post_thought;
use crate::routes::request_presigned_url::request_presigned_url;
use crate::routes::signup::signup;
use crate::routes::stream::stream;
use crate::routes::vote::vote;
use crate::setup::{get_cors, set_up_db, set_up_storage};
use redis::{Client, Connection, RedisResult};
use rocket::futures::stream::SplitSink;
use rocket::tokio::sync::Mutex;
use rocket::tokio::{self, select, task};
use rocket::{Build, Config, Rocket, State, get, launch, routes};
use rocket_cors::Cors;
use rocket_ws::Message;
use rocket_ws::stream::DuplexStream;
use sea_orm::DatabaseConnection;
use std::collections::HashMap;
use std::env;
use std::sync::Arc;
use std::time::Duration;

pub type ConnectionMapType = Arc<Mutex<HashMap<u64, Arc<Mutex<SplitSink<DuplexStream, Message>>>>>>;

#[get("/healthz")]
async fn health() {}

#[get("/readyz")]
async fn ready(db: &State<DatabaseConnection>) {
    db.ping().await.unwrap()
}

async fn main_server(
    db: DatabaseConnection,
    minio: Minio,
    metrics: PrometheusMetrics,
    cors: Cors,
    connection_map: ConnectionMapType,
) -> Rocket<Build> {
    println!("launching main_server");
    #[cfg(not(test))]
    let redis_conn = Mutex::new(redis_conn().expect("redis not available"));

    #[cfg(test)]
    let redis_conn = Mutex::new(());

    rocket::custom(Config::figment().merge(("port", 8000)))
        .manage(db)
        .manage(minio)
        .manage(connection_map)
        .manage(metrics)
        .manage(redis_conn)
        .mount(
            "/",
            routes![
                get_thoughts,
                get_thought_by_id,
                post_thought,
                change_thought_visibility,
                vote,
                request_presigned_url,
                stream,
                login,
                signup,
                change_password,
                me,
                health,
                ready,
            ],
        )
        .attach(cors)
        .attach(PrometheusFairing)
}

async fn metrics_server(db: DatabaseConnection, metrics: PrometheusMetrics) -> Rocket<Build> {
    println!("launching metrics_server");
    rocket::custom(Config::figment().merge(("port", 9000)))
        .manage(db)
        .manage(metrics)
        .mount("/", routes![metrics])
}

fn redis_conn() -> RedisResult<Connection> {
    dotenv::dotenv().ok();

    let url = env::var("REDIS_URL").map_err(|_| {
        redis::RedisError::from((
            redis::ErrorKind::InvalidClientConfig,
            "Missing REDIS_URL environment variable",
        ))
    })?;

    let client = Client::open(url)?;
    let conn = client.get_connection()?;

    Ok(conn)
}

async fn setup_redis(mut conn_map: ConnectionMapType) {
    println!("setup_redis");
    let forever = task::spawn(async move {
        let mut offset = None;
        loop {
            rocket::tokio::time::sleep(Duration::from_millis(100)).await;
            let mut conn = match redis_conn() {
                Ok(c) => c,
                Err(_e) => {
                    eprintln!("Redis connection failed");
                    continue;
                }
            };

            offset = Some(socket::redis::send_updates(&mut conn, &mut conn_map, offset).await);
        }
    });

    let _ = forever.await;
    println!("exiting redis");
}

#[launch]
async fn rocket() -> _ {
    let metrics = PrometheusMetrics::new();

    let db_conn_1 = set_up_db().await.unwrap();
    let db_conn_2 = set_up_db().await.unwrap();
    let minio = set_up_storage().await;
    let cors = get_cors();

    // this is a <number, ws_connection> map - we keep track of all websocket connections to update all listeners on like
    let connection_map: ConnectionMapType = Arc::new(Mutex::new(HashMap::new()));

    tokio::spawn(setup_redis(Arc::clone(&connection_map)));

    select! {
        _ = main_server(db_conn_1, minio, metrics.clone(), cors, connection_map).await.launch() => {},
        _ = metrics_server(db_conn_2, metrics).await.launch() => {},
    }

    rocket::build()
}

#[cfg(test)]
mod tests {
    use crate::ConnectionMapType;
    use crate::entities::thought;
    use crate::minio::Minio;
    use crate::prometheus::metrics::PrometheusMetrics;
    use rocket::tokio::sync::Mutex;
    use sea_orm::{DatabaseBackend, MockDatabase, entity::prelude::*};
    use std::collections::HashMap;
    use std::sync::Arc;

    #[async_std::test]
    async fn test_main_server_construction_does_not_panic() {
        let db = MockDatabase::new(DatabaseBackend::Postgres).into_connection();
        let minio = Minio::mock();
        let metrics = PrometheusMetrics::new();
        let cors = rocket_cors::CorsOptions::default().to_cors().unwrap();
        let connection_map: ConnectionMapType = Arc::new(Mutex::new(HashMap::new()));
        super::main_server(db, minio, metrics, cors, connection_map).await;
    }

    #[async_std::test]
    async fn test_metric_server_construction_does_not_panic() {
        let db = MockDatabase::new(DatabaseBackend::Postgres).into_connection();
        let metrics = PrometheusMetrics::new();
        super::metrics_server(db, metrics).await;
    }

    #[async_std::test]
    async fn find_thought_by_id() -> Result<(), DbErr> {
        let entry = thought::Model {
            id: 1,
            user_id: 1,
            content: String::from("Lorem ipsum dolor sit amet"),
            media_ids: Vec::new(),
            created_at: Default::default(),
            title: String::from("creative title"),
            is_anonymous: false,
            is_private: false,
        };
        let db = MockDatabase::new(DatabaseBackend::Postgres)
            .append_query_results([vec![entry.clone()]])
            .into_connection();

        assert_eq!(thought::Entity::find_by_id(1).one(&db).await?, Some(entry));
        Ok(())
    }
}
