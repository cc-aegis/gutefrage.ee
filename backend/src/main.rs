use sea_orm::ColumnTrait;
use sea_orm::QueryFilter;
use sea_orm::QueryOrder;
mod entities;
mod setup;

use crate::setup::{get_cors, set_up_db};
use entities::{prelude::*, *};
use rocket::serde::json::Json;
use rocket::{State, get, launch, patch, post, routes};
use sea_orm::prelude::Expr;
use sea_orm::{ActiveValue, DatabaseConnection, EntityTrait};
use serde::Deserialize;

#[get("/thoughts")]
async fn get_thoughts(db: &State<DatabaseConnection>) -> Json<Vec<thought::Model>> {
    let thoughts = Thought::find()
        .order_by_desc(thought::Column::CreatedAt)
        .all(&**db)
        .await
        .unwrap();
    Json(thoughts)
}

#[derive(Deserialize)]
#[serde(crate = "rocket::serde")]
struct NewThought {
    nickname: Option<String>,
    content: String,
}

#[post("/thoughts", data = "<input>")]
async fn post_thought(db: &State<DatabaseConnection>, input: Json<NewThought>) {
    let NewThought { nickname, content } = input.into_inner();

    let new_thought = thought::ActiveModel {
        nickname: ActiveValue::Set(nickname),
        content: ActiveValue::Set(content),
        upvotes: ActiveValue::Set(0),
        downvotes: ActiveValue::Set(0),
        ..Default::default()
    };

    Thought::insert(new_thought).exec(&**db).await.unwrap();
}

#[derive(Deserialize)]
#[serde(crate = "rocket::serde")]
struct VoteBody<'a> {
    #[serde(alias = "id")]
    post_id: i32,
    #[serde(alias = "type")]
    vote_type: &'a str,
}

#[patch("/vote", data = "<input>")]
async fn vote(db: &State<DatabaseConnection>, input: Json<VoteBody<'_>>) {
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
        _ => panic!("unexpected vote type: {vote_type}"),
    };
    let _ = Thought::update_many()
        .col_expr(col, expr)
        .filter(thought::Column::Id.eq(post_id))
        .exec(&**db)
        .await
        .unwrap();
}

#[launch]
async fn rocket() -> _ {
    let db = set_up_db().await.unwrap();

    rocket::build()
        .manage(db)
        .mount("/", routes![get_thoughts, post_thought, vote])
        .attach(get_cors())
}
