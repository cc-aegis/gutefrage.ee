use crate::ConnectionMapType;
use crate::entities::prelude::Thought;
use crate::entities::thought::{self, Model};
use crate::routes::stream::{WebSocketMessage, ws_message};
use rocket::futures::SinkExt;
use rocket::response::status::BadRequest;
use rocket::serde::json::Json;
use rocket::serde::{self, Deserialize};
use rocket::{State, patch};
use sea_orm::ColumnTrait;
use sea_orm::QueryFilter;
use sea_orm::prelude::Expr;
use sea_orm::{DatabaseConnection, EntityTrait};
use serde::Serialize;

const RESPONSE_INVALID_VOTE_TYPE: &str = "invalid-vote-type";
const RESPONSE_INVALID_VOTE_TARGET: &str = "invalid-vote-target";

#[derive(Deserialize, Serialize)]
#[serde(crate = "rocket::serde")]
struct VoteBody<'a> {
    #[serde(alias = "id")]
    post_id: i32,
    #[serde(alias = "type")]
    vote_type: &'a str,
}

#[allow(private_interfaces)]
#[patch("/vote", data = "<input>")]
pub async fn vote(
    db: &State<DatabaseConnection>,
    input: Json<VoteBody<'_>>,
    connection_map: &State<ConnectionMapType>,
) -> Result<(), BadRequest<&'static str>> {
    let VoteBody { post_id, vote_type } = input.into_inner();
    let (col, expr) = match vote_type {
        "upvote" => (
            thought::Column::Upvotes,
            Expr::col(thought::Column::Upvotes).add(1),
        ),
        "downvote" => (
            thought::Column::Downvotes,
            Expr::col(thought::Column::Downvotes).add(1),
        ),
        _ => Err(BadRequest(RESPONSE_INVALID_VOTE_TYPE))?,
    };

    let update_res = Thought::update_many()
        .col_expr(col, expr)
        .filter(thought::Column::Id.eq(post_id))
        .exec_with_returning(&**db)
        .await
        .unwrap();
    let Some(updated_thought) = update_res.first() else {
        return Err(BadRequest(RESPONSE_INVALID_VOTE_TARGET));
    };

    let _ = stream_like_data(connection_map, updated_thought).await;

    Ok(())
}

#[derive(Serialize)]
#[serde(crate = "rocket::serde")]
struct VoteUpdateMessage {
    #[serde(alias = "post_id")]
    post_id: i32,
    #[serde(alias = "upvotes")]
    upvotes: i32,
    #[serde(alias = "downvotes")]
    downvotes: i32,
}

async fn stream_like_data(connection_map: &State<ConnectionMapType>, updated_thought: &Model) {
    match connection_map.try_lock() {
        Ok(mut map) => {
            for connection in map.values_mut() {
                let _ = connection
                    .lock()
                    .await
                    .send(ws_message(WebSocketMessage {
                        message_id: "vote_update",
                        message_data: &VoteUpdateMessage {
                            post_id: updated_thought.id,
                            upvotes: updated_thought.upvotes,
                            downvotes: updated_thought.downvotes,
                        },
                    }))
                    .await;
            }
        }
        Err(_) => panic!("couldn't send vote update"),
    };
}

#[cfg(test)]
mod tests {
    use crate::entities::thought;
    use crate::minio::Minio;
    use crate::routes;
    use crate::routes::vote::VoteBody;
    use crate::setup::set_up_mock_client;
    use crate::vote;
    use rocket::http::Status;
    use rocket::serde::json::serde_json;
    use rocket::uri;
    use sea_orm::{DatabaseBackend, MockDatabase, MockExecResult, Transaction};

    #[async_std::test]
    async fn test_vote() {
        let thoughts = vec![thought::Model {
            id: 1,
            upvotes: 1,
            ..Default::default()
        }];
        let request_body: VoteBody<'_> = VoteBody {
            post_id: 1,
            vote_type: "upvote",
        };
        let db = MockDatabase::new(DatabaseBackend::Postgres)
            .append_query_results([thoughts])
            .append_exec_results([MockExecResult {
                last_insert_id: 1,
                rows_affected: 1,
            }]);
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
                r#"UPDATE "thought" SET "upvotes" = "upvotes" + $1 WHERE "thought"."id" = $2"#,
                [1.into(), 1.into()]
            )]
        );
    }
}
