use crate::ConnectionMapType;
use crate::routes::stream::{WebSocketMessage, ws_message};
use rocket::State;
use rocket::futures::SinkExt;
use rocket::serde::{self};
use serde::Serialize;

#[derive(Serialize)]
#[serde(crate = "rocket::serde")]
pub struct PostMessage {
    #[serde(alias = "post_id")]
    post_id: i32,
}

// todo mask user when anonymous + resolve user when not
pub async fn stream_post_addition(connection_map: &State<ConnectionMapType>, post_id: i32) {
    match connection_map.try_lock() {
        Ok(mut map) => {
            for connection in map.values_mut() {
                let _ = connection
                    .1
                    .lock()
                    .await
                    .send(ws_message(WebSocketMessage {
                        message_id: "post_add",
                        message_data: &PostMessage { post_id: post_id },
                    }))
                    .await;
            }
        }
        Err(_) => panic!("couldn't send vote update"),
    };
}

pub async fn stream_post_removal(connection_map: &State<ConnectionMapType>, post_id: i32) {
    match connection_map.try_lock() {
        Ok(mut map) => {
            for connection in map.values_mut() {
                let _ = connection
                    .1
                    .lock()
                    .await
                    .send(ws_message(WebSocketMessage {
                        message_id: "post_remove",
                        message_data: &PostMessage { post_id: post_id },
                    }))
                    .await;
            }
        }
        Err(_) => panic!("couldn't send vote update"),
    };
}
