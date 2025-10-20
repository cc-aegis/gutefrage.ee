use crate::ConnectionMapType;
use crate::routes::stream::{WebSocketMessage, ws_message};
use rocket::State;
use rocket::futures::SinkExt;
use rocket::serde::{self};
use serde::Serialize;

#[derive(Serialize, Clone, Copy)]
#[serde(crate = "rocket::serde")]
pub struct VoteUpdateMessage {
    #[serde(alias = "post_id")]
    post_id: i32,
    #[serde(alias = "upvotes")]
    upvotes: i32,
    #[serde(alias = "downvotes")]
    downvotes: i32,
}

impl VoteUpdateMessage {
    pub fn new(post_id: i32, upvotes: i32, downvotes: i32) -> Self {
        VoteUpdateMessage {
            post_id,
            upvotes,
            downvotes,
        }
    }
}

pub async fn stream_like_data(
    connection_map: &State<ConnectionMapType>,
    updated_thought: VoteUpdateMessage,
) {
    match connection_map.try_lock() {
        Ok(mut map) => {
            for connection in map.values_mut() {
                let _ = connection
                    .1
                    .lock()
                    .await
                    .send(ws_message(WebSocketMessage {
                        message_id: "vote_update",
                        message_data: updated_thought,
                    }))
                    .await;
            }
        }
        Err(_) => panic!("couldn't send vote update"),
    };
}
