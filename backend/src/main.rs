mod entities;
mod setup;

use entities::{prelude::*, *};
use rocket::{get, launch, post, routes, State};
use rocket::serde::json::Json;
use sea_orm::{ActiveValue, DatabaseConnection, EntityTrait};
use serde::Deserialize;
use crate::entities::thought::Model;
use crate::setup::set_up_db;

#[get("/thoughts")]
async fn get_thoughts(db: &State<DatabaseConnection>) -> Json<Vec<Model>> {
    let thoughts = Thought::find()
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

    Thought::insert(new_thought)
        .exec(&**db)
        .await
        .unwrap();
}

#[launch]
async fn rocket() -> _ {
    let db = set_up_db()
        .await
        .unwrap();

    rocket::build()
        .manage(db)
        .mount("/", routes![get_thoughts, post_thought])
}
