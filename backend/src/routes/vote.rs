use sea_orm::ColumnTrait;
use sea_orm::QueryFilter;
use rocket::{patch, State};
use rocket::serde::Deserialize;
use rocket::serde::json::Json;
use sea_orm::{DatabaseConnection, EntityTrait};
use sea_orm::prelude::Expr;
use crate::entities::prelude::Thought;
use crate::entities::thought;

const RESPONSE_DATABASE_ERROR: &str = "database-error";
const RESPONSE_INVALID_VOTE_TYPE: &str = "invalid-vote-type";

#[derive(Deserialize)]
#[serde(crate = "rocket::serde")]
struct VoteBody<'a> {
    #[serde(alias = "id")]
    post_id: i32,
    #[serde(alias = "type")]
    vote_type: &'a str,
}

#[allow(private_interfaces)]
#[patch("/vote", data = "<input>")]
pub async fn vote(db: &State<DatabaseConnection>, input: Json<VoteBody<'_>>) -> Result<(), &'static str> {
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
        _ => Err(RESPONSE_INVALID_VOTE_TYPE)?,
    };

    Thought::update_many()
        .col_expr(col, expr)
        .filter(thought::Column::Id.eq(post_id))
        .exec(&**db)
        .await
        .map_err(|_| RESPONSE_DATABASE_ERROR)?;
    Ok(())
}