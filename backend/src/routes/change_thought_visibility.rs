use crate::ConnectionMapType;
use crate::auth::request::Auth;
use crate::entities::prelude::Thought;
use crate::entities::thought;
use crate::socket::post::{stream_post_addition, stream_post_removal};
use crate::socket::redis::{store_new_message_id, store_removed_message_id};
use redis::Connection;
use redis::cluster_async::ClusterConnection;
use rocket::response::status::BadRequest;
use rocket::serde::json::Json;
use rocket::serde::{self, Deserialize};
use rocket::tokio::sync::Mutex;
use rocket::{State, patch};
use sea_orm::{ActiveModelTrait, ColumnTrait, QueryFilter};
use sea_orm::{DatabaseConnection, EntityTrait};
use sea_orm::{QuerySelect, Set};
use serde::Serialize;
use std::ops::DerefMut;

const RESPONSE_THOUGHT_DOES_NOT_EXIST: &str = "thought-does-not-exist";

#[derive(Serialize, Deserialize)]
#[serde(crate = "rocket::serde")]
struct VisibilityBody {
    post_id: i32,
    target_visibility: VisibilityType,
}

#[derive(Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "lowercase")]
enum VisibilityType {
    Private,
    Public,
}

#[allow(private_interfaces)]
#[patch("/change_thought_visibility", data = "<input>")]
pub async fn change_thought_visibility(
    db: &State<DatabaseConnection>,
    input: Json<VisibilityBody>,
    auth: Auth,
    redis_conn: &State<Mutex<Connection>>,
) -> Result<(), BadRequest<&'static str>> {
    let VisibilityBody {
        post_id,
        target_visibility,
    } = input.into_inner();

    let user_id = auth.user_id;

    let thought: Option<thought::Model> = Thought::find_by_id(post_id)
        .filter(thought::Column::UserId.eq(user_id))
        .group_by(thought::Column::Id)
        .one(&**db)
        .await
        .map_err(|_| BadRequest(RESPONSE_THOUGHT_DOES_NOT_EXIST))?;
    let mut thought: thought::ActiveModel = thought.unwrap().into();
    if thought.is_private.take().unwrap() == (target_visibility == VisibilityType::Private) {
        return Ok(());
    }
    thought.is_private = Set(target_visibility == VisibilityType::Private);
    let thought: thought::Model = thought
        .update(&**db)
        .await
        .map_err(|_| BadRequest(RESPONSE_THOUGHT_DOES_NOT_EXIST))?;

    if target_visibility == VisibilityType::Public {
        let _ = store_new_message_id(redis_conn.lock().await.deref_mut(), thought.id).await;
    } else {
        let _ = store_removed_message_id(redis_conn.lock().await.deref_mut(), thought.id).await;
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::minio::Minio;
    use crate::setup::set_up_mock_client;
    use migration::Value::BigUnsigned;
    use rocket::serde::json::serde_json;
    use rocket::{routes, uri};
    use sea_orm::{DatabaseBackend, MockDatabase, MockExecResult, Transaction};

    #[test]
    fn test_change_thought_visibility() {
        let db = MockDatabase::new(DatabaseBackend::Postgres)
            .append_query_results([vec![thought::Model {
                id: 0,
                is_private: false,
                ..Default::default()
            }]])
            .append_exec_results([MockExecResult {
                last_insert_id: 0,
                rows_affected: 1,
            }]);
        let (client, db) =
            set_up_mock_client(db, Minio::mock(), routes![change_thought_visibility]);
        let response = client
            .patch(uri!(change_thought_visibility))
            .body(
                serde_json::to_string(&VisibilityBody {
                    post_id: 0,
                    target_visibility: VisibilityType::Private,
                })
                .unwrap(),
            )
            .dispatch();

        assert_eq!(
            db.into_transaction_log(),
            [
                Transaction::from_sql_and_values(
                    DatabaseBackend::Postgres,
                    "SELECT \"thought\".\"id\", \"thought\".\"content\", \"thought\".\"created_at\", \"thought\".\"title\", \"thought\".\"media_ids\", \"thought\".\"user_id\", \"thought\".\"is_anonymous\", \"thought\".\"is_private\" FROM \"thought\" WHERE \"thought\".\"id\" = $1 AND \"thought\".\"user_id\" = $2 GROUP BY \"thought\".\"id\" LIMIT $3",
                    [0.into(), 0.into(), BigUnsigned(Some(1))],
                ),
                Transaction::from_sql_and_values(
                    DatabaseBackend::Postgres,
                    "UPDATE \"thought\" SET \"is_private\" = $1 WHERE \"thought\".\"id\" = $2 RETURNING \"id\", \"content\", \"created_at\", \"title\", \"media_ids\", \"user_id\", \"is_anonymous\", \"is_private\"",
                    [true.into(), 0.into()]
                )
            ]
        );
    }
}
