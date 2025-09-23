use crate::entities::prelude::Thought;
use crate::entities::thought;
use rocket::response::status::BadRequest;
use rocket::serde::Deserialize;
use rocket::serde::json::Json;
use rocket::{State, patch};
use sea_orm::ColumnTrait;
use sea_orm::QueryFilter;
use sea_orm::prelude::Expr;
use sea_orm::{DatabaseConnection, EntityTrait};
use serde::Serialize;

const RESPONSE_INVALID_VOTE_TYPE: &str = "invalid-vote-type";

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

    Thought::update_many()
        .col_expr(col, expr)
        .filter(thought::Column::Id.eq(post_id))
        .exec(&**db)
        .await
        .unwrap();
    Ok(())
}
#[cfg(test)]
mod tests {
    use crate::entities::thought;
    use crate::minio::Minio;
    use crate::routes;
    use crate::routes::vote::VoteBody;
    use crate::vote;
    use rocket::http::Status;
    use rocket::local::blocking::Client;
    use rocket::serde::json::serde_json;
    use rocket::uri;
    use sea_orm::{DatabaseBackend, DatabaseConnection, MockDatabase, MockExecResult, Transaction};

    #[async_std::test]
    async fn test_vote() {
        let thought = vec![thought::Model {
            id: 1,
            upvotes: 1,
            ..Default::default()
        }];
        let request_body: VoteBody<'_> = VoteBody {
            post_id: 1,
            vote_type: "upvote",
        };
        let db: DatabaseConnection = MockDatabase::new(DatabaseBackend::Postgres)
            .append_query_results([thought.clone()])
            .append_exec_results([MockExecResult {
                last_insert_id: 1,
                rows_affected: 1,
            }])
            .into_connection();
        // TODO: refactor
        let db_clone = match &db {
            DatabaseConnection::MockDatabaseConnection(db) => {
                DatabaseConnection::MockDatabaseConnection(db.clone())
            }
            _ => unreachable!(),
        };
        let minio = Minio::mock();
        let rocket = rocket::build()
            .manage(db_clone)
            .manage(minio)
            .mount("/", routes![vote]);
        let client = Client::tracked(rocket).expect("valid rocket instance");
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
