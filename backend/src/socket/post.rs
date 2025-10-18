use crate::ConnectionMapType;
use crate::entities::thought;
use crate::routes::stream::{WebSocketMessage, ws_message};
use rocket::State;
use rocket::futures::SinkExt;
use rocket::serde::{self};
use serde::Serialize;

#[derive(Serialize)]
#[serde(crate = "rocket::serde")]
struct PostAddMessage {
    post: thought::Model,
}

// todo mask user when anonymous + resolve user when not
pub async fn stream_post_addition(connection_map: &State<ConnectionMapType>, post: thought::Model) {
    match connection_map.try_lock() {
        Ok(mut map) => {
            for connection in map.values_mut() {
                let _ = connection
                    .lock()
                    .await
                    .send(ws_message(WebSocketMessage {
                        message_id: "post_add",
                        message_data: &PostAddMessage { post: post.clone() },
                    }))
                    .await;
            }
        }
        Err(_) => panic!("couldn't send vote update"),
    };
}

#[derive(Serialize)]
#[serde(crate = "rocket::serde")]
struct _PostRemoveMessage {
    #[serde(alias = "post_id")]
    post_id: i32,
}

pub async fn _stream_post_removal(connection_map: &State<ConnectionMapType>, post_id: i32) {
    match connection_map.try_lock() {
        Ok(mut map) => {
            for connection in map.values_mut() {
                let _ = connection
                    .lock()
                    .await
                    .send(ws_message(WebSocketMessage {
                        message_id: "post_remove",
                        message_data: &_PostRemoveMessage { post_id: post_id },
                    }))
                    .await;
            }
        }
        Err(_) => panic!("couldn't send vote update"),
    };
}
