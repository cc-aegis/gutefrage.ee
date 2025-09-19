use std::ops::{Range, RangeInclusive};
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

const ACCEPTED_USERNAME_LENGTH: RangeInclusive<usize> = 3..=40;
const ACCEPTED_THOUGHT_LENGTH: RangeInclusive<usize> = 1..=480;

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

fn filter_length(str: &str, accepted_length: RangeInclusive<usize>) -> Option<String> {
    let trimmed = str.trim();
    accepted_length.contains(&trimmed.len())
        .then(|| trimmed.to_string())
}

#[post("/thoughts", data = "<input>")]
async fn post_thought(db: &State<DatabaseConnection>, input: Json<NewThought>) {
    let NewThought { nickname, content } = input.into_inner();

    let nickname = nickname
        .and_then(|nickname| filter_length(&nickname, ACCEPTED_USERNAME_LENGTH));
    let content = filter_length(&content, ACCEPTED_THOUGHT_LENGTH)
        .expect("invalid thought length");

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

#[cfg(test)]
mod tests {
    use crate::entities::thought;
    use sea_orm::{entity::prelude::*, DatabaseBackend, DatabaseConnection, MockDatabase};
    use super::get_thoughts;
    use rocket::local::blocking::Client;
    use rocket::http::Status;
    use rocket::{routes, uri};
    use rocket::serde::json::Json;

    #[async_std::test]
    async fn find_thought_by_id() -> Result<(), DbErr> {
        let db = MockDatabase::new(DatabaseBackend::Postgres)
            .append_query_results([
                vec![thought::Model {
                    id: 1,
                    nickname: None,
                    upvotes: 0,
                    downvotes: 0,
                    content: String::from("Lorem ipsum dolor sit amet"),
                    created_at: Default::default(),
                }]
            ]).into_connection();

        assert_eq!(
            thought::Entity::find_by_id(1).one(&db).await?,
            Some(thought::Model {
                id: 1,
                nickname: None,
                upvotes: 0,
                downvotes: 0,
                content: String::from("Lorem ipsum dolor sit amet"),
                created_at: Default::default(),
            })
        );
        Ok(())
    }

    #[test]
    fn test_get_thoughts() {
        let all_thoughts = vec![
            thought::Model { id: 1, content: String::from("test"), ..Default::default() },
            thought::Model { id: 2, content: String::from("another test"), ..Default::default() },
        ];
        let db: DatabaseConnection = MockDatabase::new(DatabaseBackend::Postgres)
            .append_query_results([all_thoughts.clone()])
            .into_connection();
        let rocket = rocket::build()
            .manage(db)
            .mount("/", routes![get_thoughts]);
        let client = Client::tracked(rocket)
            .expect("valid rocket instance");
        let response = client
            .get(uri!(super::get_thoughts))
            .dispatch();
        assert_eq!(response.status(), Status::Ok);
        assert_eq!(*response.into_json::<Vec<thought::Model>>().unwrap(), *Json(all_thoughts));
    }
}