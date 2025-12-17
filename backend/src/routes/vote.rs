use crate::ConnectionMapType;
use crate::auth::request::Auth;
use crate::entities::prelude::{Thought, Vote};
use crate::entities::sea_orm_active_enums::VoteType;
use crate::socket::redis::store_vote;
use crate::socket::vote::{VoteUpdateMessage, stream_like_data};
use redis::Connection;
use redis::cluster_async::ClusterConnection;
use rocket::response::status::BadRequest;
use rocket::serde::json::Json;
use rocket::serde::{self, Deserialize};
use rocket::tokio::sync::Mutex;
use rocket::{State, patch};
use sea_orm::PaginatorTrait;
use sea_orm::QueryFilter;
use sea_orm::{ColumnTrait, Set};
use sea_orm::{DatabaseConnection, EntityTrait};
use serde::Serialize;
use std::ops::DerefMut;

const RESPONSE_THOUGHT_DOES_NOT_EXIST: &str = "thought-does-not-exist";

#[derive(Serialize, Deserialize)]
#[serde(crate = "rocket::serde")]
struct VoteBody {
    #[serde(alias = "id")]
    post_id: i32,
    #[serde(alias = "type")]
    vote_type: UpdatedVoteType,
}

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
enum UpdatedVoteType {
    Upvote,
    Downvote,
    Neutral,
}

#[allow(private_interfaces)]
#[patch("/vote", data = "<input>")]
pub async fn vote(
    db: &State<DatabaseConnection>,
    input: Json<VoteBody>,
    auth: Auth,
    redis_conn: &State<Mutex<Connection>>,
) -> Result<(), BadRequest<&'static str>> {
    let VoteBody { post_id, vote_type } = input.into_inner();

    let user_id = auth.user_id;
    use crate::entities::vote as vote_entity;

    let _ = Thought::find_by_id(post_id)
        .one(&**db)
        .await
        .map_err(|_| BadRequest(RESPONSE_THOUGHT_DOES_NOT_EXIST))?;

    // not ideal at all
    Vote::delete_by_id((post_id, user_id))
        .exec(&**db)
        .await
        .unwrap();
    match &vote_type {
        UpdatedVoteType::Upvote | UpdatedVoteType::Downvote => {
            let vote = vote_entity::ActiveModel {
                post: Set(post_id),
                user: Set(user_id),
                vote_type: Set(match vote_type {
                    UpdatedVoteType::Upvote => VoteType::Upvote,
                    UpdatedVoteType::Downvote => VoteType::Downvote,
                    UpdatedVoteType::Neutral => unreachable!(),
                }),
            };
            Vote::insert(vote).exec(&**db).await.unwrap();
        }
        UpdatedVoteType::Neutral => {}
    }

    let total_upvotes = Vote::find()
        .filter(vote_entity::Column::Post.eq(post_id))
        .filter(vote_entity::Column::VoteType.eq(VoteType::Upvote))
        .count(&**db)
        .await
        .unwrap() as i32;
    let total_downvotes = Vote::find()
        .filter(vote_entity::Column::Post.eq(post_id))
        .filter(vote_entity::Column::VoteType.eq(VoteType::Downvote))
        .count(&**db)
        .await
        .unwrap() as i32;

    let _ = store_vote(
        redis_conn.lock().await.deref_mut(),
        &VoteUpdateMessage::new(post_id, total_upvotes, total_downvotes),
    )
    .await;

    Ok(())
}

#[cfg(test)]
mod tests {
    use crate::entities::sea_orm_active_enums::VoteType;
    use crate::entities::thought;
    use crate::entities::vote::Model;
    use crate::minio::Minio;
    use crate::routes;
    use crate::routes::vote::VoteBody;
    use crate::setup::set_up_mock_client;
    use crate::vote;
    use rocket::http::Status;
    use rocket::serde::json::serde_json;
    use rocket::uri;
    use sea_orm::{DatabaseBackend, MockDatabase, MockExecResult, Transaction};

    #[ignore]
    #[async_std::test]
    async fn test_vote() {
        let thoughts = vec![thought::Model {
            id: 1,
            ..Default::default()
        }];
        let request_body: VoteBody = VoteBody {
            post_id: 1,
            vote_type: routes::vote::UpdatedVoteType::Upvote,
        };
        let db = MockDatabase::new(DatabaseBackend::Postgres)
            .append_query_results([thoughts]) // thought exists
            .append_exec_results([MockExecResult {
                // delete vote
                last_insert_id: 1,
                rows_affected: 1,
            }])
            .append_exec_results([MockExecResult {
                // set vote
                last_insert_id: 1,
                rows_affected: 1,
            }])
            .append_query_results([vec![Model {
                // get upvotes
                post: 1,
                user: 0,
                vote_type: VoteType::Upvote,
            }]])
            .append_query_results([vec![Model {
                // get upvotes
                post: 1,
                user: 0,
                vote_type: VoteType::Upvote,
            }]]); // get downvotes
        let (client, db) = set_up_mock_client(db, Minio::mock(), routes![vote]);
        let response = client
            .patch(uri!(super::vote))
            .body(serde_json::to_string(&request_body).unwrap())
            .dispatch();
        assert_eq!(response.status(), Status::Ok);
        assert_eq!(
            db.into_transaction_log(),
            [Transaction::from_sql_and_values(
                DatabaseBackend::Postgres,
                r#"UPDATE "thought" SET "upvotes" = "upvotes" + $1 WHERE "thought"."id" = $2 RETURNING "id", "content", "upvotes", "downvotes", "created_at", "title", "media_ids", "user_id", "is_anonymous""#,
                [1.into(), 1.into()]
            )]
        );
    }
}
