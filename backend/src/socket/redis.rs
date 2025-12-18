use crate::ConnectionMapType;
use crate::socket::post::{stream_post_addition, stream_post_removal};
use crate::socket::vote::{VoteUpdateMessage, stream_like_data};
use redis::{Connection, TypedCommands};

pub async fn store_new_message_id(redis_conn: &mut Connection, post_message_id: i32) {
    if let Err(err) = redis_conn.rpush::<_, _>("post.id", post_message_id) {
        eprintln!("Failed to store post.id: {err}");
    }
}

pub async fn store_removed_message_id(redis_conn: &mut Connection, post_message_id: i32) {
    if let Err(err) = redis_conn.rpush::<_, _>("removed.id", post_message_id) {
        eprintln!("Failed to store removed.id: {err}");
    }
}

pub async fn store_vote(redis_conn: &mut Connection, vote: &VoteUpdateMessage) {
    if let Err(err) = redis_conn.rpush::<_, _>("vote.id", vote.post_id) {
        eprintln!("Failed to store vote.id: {err}");
    }
    if let Err(err) = redis_conn.rpush::<_, _>("vote.upvotes", vote.upvotes) {
        eprintln!("Failed to store vote.upvotes: {err}");
    }
    if let Err(err) = redis_conn.rpush::<_, _>("vote.downvotes", vote.downvotes) {
        eprintln!("Failed to store vote.downvotes: {err}");
    }
}

fn get_i32s_from_list(conn: &mut Connection, key: &str, start: usize, end: usize) -> Vec<i32> {
    let Ok(strings): Result<Vec<String>, _> = conn.lrange(key, start as isize, end as isize) else {
        eprintln!("Failed to read list: {key}");
        return Vec::new();
    };

    strings
        .into_iter()
        .filter_map(|s| match s.parse::<i32>() {
            Ok(v) => Some(v),
            Err(err) => {
                eprintln!("Failed to parse '{s}' from {key}: {err}");
                None
            }
        })
        .collect()
}

pub async fn send_updates(
    redis_conn: &mut Connection,
    conn_map: &mut ConnectionMapType,
    offset: Option<(usize, usize, usize)>,
) -> (usize, usize, usize) {
    let post_len = redis_conn.llen("post.id").unwrap_or(0);
    let removed_len = redis_conn.llen("removed.id").unwrap_or(0);

    let vote_len = redis_conn
        .llen("vote.id")
        .ok()
        .zip(redis_conn.llen("vote.upvotes").ok())
        .zip(redis_conn.llen("vote.downvotes").ok())
        .map(|((a, b), c)| a.min(b).min(c))
        .unwrap_or(0);

    if let Some((post_offset, removed_offset, vote_offset)) = offset {
        for post_id in get_i32s_from_list(redis_conn, "post.id", post_offset, post_len) {
            stream_post_addition(conn_map, post_id).await;
        }

        for post_id in get_i32s_from_list(redis_conn, "removed.id", removed_offset, removed_len) {
            stream_post_removal(conn_map, post_id).await;
        }

        let post_ids = get_i32s_from_list(redis_conn, "vote.id", vote_offset, vote_len);
        let upvotes = get_i32s_from_list(redis_conn, "vote.upvotes", vote_offset, vote_len);
        let downvotes = get_i32s_from_list(redis_conn, "vote.downvotes", vote_offset, vote_len);

        for ((post_id, upvotes), downvotes) in post_ids.into_iter().zip(upvotes).zip(downvotes) {
            stream_like_data(
                conn_map,
                VoteUpdateMessage::new(post_id, upvotes, downvotes),
            )
            .await;
        }
    }

    (post_len, removed_len, vote_len)
}
