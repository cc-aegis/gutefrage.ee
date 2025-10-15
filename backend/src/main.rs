mod entities;
mod minio;
mod routes;
mod setup;

use std::collections::HashMap;
use std::sync::Arc;

use crate::routes::get_thoughts::get_thoughts;
use crate::routes::post_thought::post_thought;
use crate::routes::request_presigned_url::request_presigned_url;
use crate::routes::stream_like::stream_vote;
use crate::routes::vote::vote;
use crate::setup::{get_cors, set_up_db, set_up_storage};
use rocket::futures::stream::SplitSink;
use rocket::tokio::sync::Mutex;
use rocket::{launch, routes};
use rocket_ws::Message;
use rocket_ws::stream::DuplexStream;

pub type ConnectionMapType = Arc<Mutex<HashMap<i32, Arc<Mutex<SplitSink<DuplexStream, Message>>>>>>;

#[launch]
async fn rocket() -> _ {
    let db = set_up_db().await.unwrap();
    let minio = set_up_storage().await;

    // this is a <number, ws_connection> map - we keep track of all websocket connections to update all listeners on like
    let connection_map: ConnectionMapType = Arc::new(Mutex::new(HashMap::new()));

    rocket::build()
        .manage(db)
        .manage(minio)
        .manage(connection_map)
        .mount(
            "/",
            routes![
                get_thoughts,
                post_thought,
                vote,
                request_presigned_url,
                stream_vote,
            ],
        )
        .attach(get_cors())
}

#[cfg(test)]
mod tests {
    use crate::entities::thought;
    use sea_orm::{DatabaseBackend, MockDatabase, entity::prelude::*};

    #[async_std::test]
    async fn find_thought_by_id() -> Result<(), DbErr> {
        let db = MockDatabase::new(DatabaseBackend::Postgres)
            .append_query_results([vec![thought::Model {
                id: 1,
                nickname: None,
                upvotes: 0,
                downvotes: 0,
                content: String::from("Lorem ipsum dolor sit amet"),
                media_ids: Vec::new(),
                created_at: Default::default(),
                title: String::from("creative title"),
            }]])
            .into_connection();

        assert_eq!(
            thought::Entity::find_by_id(1).one(&db).await?,
            Some(thought::Model {
                id: 1,
                nickname: None,
                upvotes: 0,
                downvotes: 0,
                content: String::from("Lorem ipsum dolor sit amet"),
                media_ids: Vec::new(),
                created_at: Default::default(),
                title: String::from("creative title"),
            })
        );
        Ok(())
    }
}
