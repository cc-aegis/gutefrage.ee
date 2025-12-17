use crate::ConnectionMapType;
use crate::routes::stream::{WebSocketMessage, ws_message};
use rocket::futures::SinkExt;
use rocket::serde::{self};
use serde::Serialize;

#[derive(Serialize, Clone, Copy)]
#[serde(crate = "rocket::serde")]
pub struct VoteUpdateMessage {
    #[serde(alias = "post_id")]
    pub post_id: i32,
    #[serde(alias = "upvotes")]
    pub upvotes: i32,
    #[serde(alias = "downvotes")]
    pub downvotes: i32,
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
    connection_map: &ConnectionMapType,
    updated_thought: VoteUpdateMessage,
) {
    match connection_map.try_lock() {
        Ok(mut map) => {
            for connection in map.values_mut() {
                let _ = connection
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

#[cfg(test)]
mod tests {
    use std::{collections::HashMap, sync::Arc};

    use rocket::{State, tokio::sync::Mutex};

    use crate::ConnectionMapType;
    use crate::socket::vote::{VoteUpdateMessage, stream_like_data};

    #[async_std::test]
    async fn test_empty_stream_voting() {
        let connection_map: ConnectionMapType = Arc::new(Mutex::new(HashMap::new()));
        stream_like_data(
            State::from(&connection_map),
            VoteUpdateMessage::new(1, 2, 3),
        )
        .await;
    }
}
