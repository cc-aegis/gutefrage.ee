use std::sync::Arc;

use rand::Rng;
use rocket::serde::{self, Serialize};
use rocket::{State, futures::SinkExt, get, tokio::sync::Mutex};
use rocket_ws;

use crate::ConnectionMapType;
use crate::auth::request::AuthOptional;

#[get("/stream")]
pub async fn stream<'a>(
    ws: rocket_ws::WebSocket,
    auth: AuthOptional,
    connection_map: &State<ConnectionMapType>,
) -> rocket_ws::Channel<'_> {
    use rocket::futures::StreamExt;

    ws.channel(move |stream| {
        Box::pin(async move {
            let (sender, mut receiver) = stream.split();
            let arc_sender = Arc::new(Mutex::new(sender));

            // save incoming connection
            let connection_id = rand::rng().random::<u64>();
            match connection_map.try_lock() {
                Ok(mut res) => {
                    res.insert(connection_id, (auth.user_id, arc_sender.clone()));
                    println!("connection something saved")
                }
                Err(_) => {
                    panic!("connection not saved")
                }
            }

            while let Some(message) = receiver.next().await {
                // let _ = stream.send(message?).await;
                match message {
                    Ok(res) => {
                        if let rocket_ws::Message::Close(_) = res {
                            let _ = arc_sender.lock().await.close();
                            connection_map.lock().await.remove(&connection_id);
                        }
                    }
                    Err(_) => {
                        let _ = arc_sender.lock().await.close();
                        connection_map.lock().await.remove(&connection_id);
                    }
                }
            }

            Ok(())
        })
    })
}

#[derive(Serialize)]
#[serde(crate = "rocket::serde")]
pub struct WebSocketMessage<'a, T>
where
    T: Serialize,
{
    pub message_id: &'a str,
    pub message_data: T,
}

pub fn ws_message<T: Serialize>(message: WebSocketMessage<T>) -> rocket_ws::Message {
    rocket_ws::Message::Text(serde::json::to_string(&message).unwrap())
}
