use crate::minio::Minio;
use dotenv::dotenv;
use migration::Migrator;
use migration::MigratorTrait;
use minio::s3::Client;
use minio::s3::creds::StaticProvider;
use minio::s3::response::BucketExistsResponse;
use minio::s3::types::S3Api;
#[cfg(test)]
use rocket::Route;
use rocket_cors::AllowedOrigins;
use rocket_cors::Cors;
use sea_orm::Database;
use sea_orm::*;
use std::env;
#[cfg(test)]
use std::sync::Arc;

pub(super) async fn set_up_db() -> Result<DatabaseConnection, DbErr> {
    dotenv().ok();

    // create database if it does not exist
    // note: the + "postgres" ensures that we connect to the postgres system database as the user fallback or desired database might not exists
    // this is especially the case for the postgres:alpine docker image when setup with docker compose
    let database_url_short = env::var("DATABASE_URL_SHORT").unwrap() + "postgres";
    let postgres_db = env::var("POSTGRES_DB").unwrap();

    let db = Database::connect(database_url_short).await?;
    let _ = db
        .execute(Statement::from_string(
            db.get_database_backend(),
            format!("CREATE DATABASE \"{postgres_db}\";"),
        ))
        .await;

    // connect to database
    let database_url = env::var("DATABASE_URL").unwrap();
    let db = Database::connect(&database_url).await?;

    Migrator::up(&db, None).await.unwrap();
    Ok(db)
}

pub fn get_cors() -> Cors {
    dotenv().ok();
    let frontend_url = env::var("FRONTEND_URL").unwrap();

    let allowed_origins = AllowedOrigins::some_exact(&[&frontend_url]);
    let options = rocket_cors::CorsOptions {
        allowed_origins,
        allow_credentials: true,
        ..Default::default()
    };
    options.to_cors().unwrap()
}

pub async fn set_up_storage() -> Minio {
    dotenv().ok();
    let root_user = env::var("MINIO_ROOT_USER").unwrap();
    let root_password = env::var("MINIO_ROOT_PASSWORD").unwrap();
    let endpoint = env::var("MINIO_ENDPOINT").unwrap();

    let provider = StaticProvider::new(&root_user, &root_password, None);

    let client = Client::new(
        endpoint.parse().unwrap(),
        Some(Box::new(provider)),
        None,
        None,
    )
    .unwrap();

    // ensure bucket for user generated content
    let bucket = env::var("MINIO_BUCKET_NAME").unwrap();
    let exists_resp: BucketExistsResponse = client.bucket_exists(&bucket).send().await.unwrap();
    if !exists_resp.exists {
        client.create_bucket(&bucket).send().await.unwrap();
    }

    // allow public read of user-generated content bucket
    let config = format!(
        r#"{{
            "Version": "2012-10-17",
            "Statement": [
                {{
                    "Action": ["s3:GetObject"],
                    "Effect": "Allow",
                    "Principal": {{"AWS": ["*"]}},
                    "Resource": ["arn:aws:s3:::{0}/*"]
                }}
            ]
        }}"#,
        &bucket
    );
    client
        .put_bucket_policy(&bucket)
        .config(config.to_owned())
        .send()
        .await
        .unwrap();

    Minio::from(client, bucket, endpoint)
}

#[cfg(not(tarpaulin_include))]
#[cfg(test)]
pub fn set_up_mock_client(
    db: MockDatabase,
    minio: Minio,
    routes: impl Into<Vec<Route>>,
) -> (rocket::local::blocking::Client, DatabaseConnection) {
    use crate::ConnectionMapType;
    use rocket::tokio::sync::Mutex;
    use std::collections::HashMap;

    let db = Arc::new(MockDatabaseConnection::new(db));
    let connection_map: ConnectionMapType = Arc::new(Mutex::new(HashMap::new()));
    let rocket = rocket::build()
        .manage(DatabaseConnection::MockDatabaseConnection(Arc::clone(&db)))
        .manage(minio)
        .manage(connection_map)
        .mount("/", routes);
    let client = rocket::local::blocking::Client::tracked(rocket).unwrap();
    (client, DatabaseConnection::MockDatabaseConnection(db))
}

#[cfg(test)]
mod tests {
    use crate::{
        set_up_db,
        setup::{get_cors, set_up_storage},
    };

    #[async_std::test]
    async fn setup_returns_ok() {
        assert!(set_up_db().await.is_ok())
    }

    #[test]
    fn cors_not_panics() {
        get_cors();
    }

    #[async_std::test]
    async fn storage_not_panics() {
        set_up_storage().await;
    }
}
