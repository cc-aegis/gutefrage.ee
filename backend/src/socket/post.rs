use crate::ConnectionMapType;
use crate::entities::thought;
use crate::routes::stream::{WebSocketMessage, ws_message};
use rocket::State;
use rocket::futures::SinkExt;
use rocket::serde::{self};
use serde::Serialize;

#[derive(Serialize)]
#[serde(crate = "rocket::serde")]
pub struct PostAddMessage {
    pub post: thought::Model,
    pub upvotes: i64,
    pub downvotes: i64,
}

impl PostAddMessage {
    pub fn new(post: thought::Model, upvotes: i64, downvotes: i64) -> Self {
        PostAddMessage {
            post,
            upvotes,
            downvotes,
        }
    }
}

// todo mask user when anonymous + resolve user when not
pub async fn stream_post_addition(
    connection_map: &State<ConnectionMapType>,
    post: PostAddMessage,
    blacklist: &[i32],
) {
    match connection_map.try_lock() {
        Ok(mut map) => {
            for connection in map
                .values_mut()
                .filter(|con| con.0.is_none_or(|id| !blacklist.contains(&id)))
            {
                let _ = connection
                    .1
                    .lock()
                    .await
                    .send(ws_message(WebSocketMessage {
                        message_id: "post_add",
                        message_data: &post,
                    }))
                    .await;
            }
        }
        Err(_) => panic!("couldn't send vote update"),
    };
}

#[derive(Serialize)]
#[serde(crate = "rocket::serde")]
pub struct PostRemoveMessage {
    #[serde(alias = "post_id")]
    post_id: i32,
}

pub async fn stream_post_removal(
    connection_map: &State<ConnectionMapType>,
    post_id: i32,
    blacklist: &[i32],
) {
    match connection_map.try_lock() {
        Ok(mut map) => {
            for connection in map
                .values_mut()
                .filter(|con| con.0.is_none_or(|id| !blacklist.contains(&id)))
            {
                let _ = connection
                    .1
                    .lock()
                    .await
                    .send(ws_message(WebSocketMessage {
                        message_id: "post_remove",
                        message_data: &PostRemoveMessage { post_id: post_id },
                    }))
                    .await;
            }
        }
        Err(_) => panic!("couldn't send vote update"),
    };
}
