use crate::ConnectionMapType;
use crate::entities::thought::Model;
use crate::routes::stream::{WebSocketMessage, ws_message};
use rocket::State;
use rocket::futures::SinkExt;
use rocket::serde::{self};
use serde::Serialize;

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

pub async fn stream_like_data(connection_map: &State<ConnectionMapType>, updated_thought: &Model) {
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
