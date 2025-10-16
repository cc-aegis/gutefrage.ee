use std::sync::Arc;

use rand::Rng;
use rocket::{State, futures::SinkExt, get, tokio::sync::Mutex};
use rocket_ws;

use crate::ConnectionMapType;

#[get("/stream_vote")]
pub async fn stream_vote<'a>(
    ws: rocket_ws::WebSocket,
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
                    res.insert(connection_id, arc_sender.clone());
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
