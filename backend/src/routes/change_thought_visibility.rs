use crate::ConnectionMapType;
use crate::auth::request::Auth;
use crate::entities::prelude::Thought;
use crate::entities::{thought, vote};
use crate::socket::post::{PostAddMessage, stream_post_addition, stream_post_removal};
use migration::{Expr, Func, IntoCondition};
use rocket::response::status::BadRequest;
use rocket::serde::json::Json;
use rocket::serde::{self, Deserialize};
use rocket::{State, patch};
use sea_orm::{ActiveModelTrait, ColumnTrait, FromQueryResult, QueryFilter, RelationTrait};
use sea_orm::{DatabaseConnection, EntityTrait};
use sea_orm::{QuerySelect, Set};
use serde::Serialize;

const RESPONSE_NO_MATCHING_THOUGHT: &str = "no-matching-thought";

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

#[derive(FromQueryResult)]
pub struct VoteCounts {
    pub upvotes: Option<i64>,
    pub downvotes: Option<i64>,
}

#[allow(private_interfaces)]
#[patch("/change_thought_visibility", data = "<input>")]
pub async fn change_thought_visibility(
    db: &State<DatabaseConnection>,
    input: Json<VisibilityBody>,
    auth: Auth,
    connection_map: &State<ConnectionMapType>,
) -> Result<(), BadRequest<&'static str>> {
    let VisibilityBody {
        post_id,
        target_visibility,
    } = input.into_inner();

    let user_id = auth.user_id;

    let thought: Option<thought::Model> = Thought::find_by_id(post_id)
        .filter(thought::Column::UserId.eq(user_id))
        .join(
            sea_orm::JoinType::RightJoin,
            vote::Relation::Thought
                .def()
                .rev()
                .on_condition(move |_left, right| {
                    Expr::col((right, vote::Column::Post))
                        .eq(post_id)
                        .into_condition()
                }),
        )
        .group_by(thought::Column::Id)
        .one(&**db)
        .await
        .map_err(|_| BadRequest(RESPONSE_NO_MATCHING_THOUGHT))?;
    let mut thought: thought::ActiveModel = thought.unwrap().into();
    if thought.is_private.take().unwrap() == (target_visibility == VisibilityType::Public) {
        return Ok(());
    }
    thought.is_private = Set(target_visibility == VisibilityType::Public);
    let thought: thought::Model = thought
        .update(&**db)
        .await
        .map_err(|_| BadRequest(RESPONSE_NO_MATCHING_THOUGHT))?;

    if target_visibility == VisibilityType::Public {
        // also fetch likes & dislikes
        let vote_counts = vote::Entity::find()
            .select_only()
            .expr_as(
                Func::count(Expr::case(
                    Expr::col(vote::Column::VoteType)
                        .cast_as("text")
                        .eq("upvote"),
                    1,
                )),
                "upvotes",
            )
            .expr_as(
                Func::count(Expr::case(
                    Expr::col(vote::Column::VoteType)
                        .cast_as("text")
                        .eq("downvote"),
                    1,
                )),
                "downvotes",
            )
            .filter(vote::Column::Post.eq(post_id))
            .into_model::<VoteCounts>()
            .one(&**db)
            .await
            .unwrap();
        let unwrapped_vote_counts = vote_counts.unwrap_or(VoteCounts {
            upvotes: Some(0),
            downvotes: Some(0),
        });
        let _ = stream_post_addition(
            connection_map,
            PostAddMessage {
                post: thought,
                upvotes: unwrapped_vote_counts.upvotes.unwrap_or(0),
                downvotes: unwrapped_vote_counts.downvotes.unwrap_or(0),
            },
        )
        .await;
    } else {
        let _ = stream_post_removal(connection_map, thought.id).await;
    }

    Ok(())
}
