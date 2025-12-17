use crate::ConnectionMapType;
use crate::socket::post::{stream_post_addition, stream_post_removal};
use crate::socket::vote::{VoteUpdateMessage, stream_like_data};
use redis::{Connection, TypedCommands};

pub async fn store_new_message_id(redis_conn: &mut Connection, post_message_id: i32) {
    redis_conn.rpush("post.id", post_message_id).unwrap();
}

pub async fn store_removed_message_id(redis_conn: &mut Connection, post_message_id: i32) {
    redis_conn.rpush("removed.id", post_message_id).unwrap();
}

pub async fn store_vote(redis_conn: &mut Connection, vote_update_message: &VoteUpdateMessage) {
    redis_conn
        .rpush("vote.id", vote_update_message.post_id)
        .unwrap();
    redis_conn
        .rpush("vote.upvotes", vote_update_message.upvotes)
        .unwrap();
    redis_conn
        .rpush("vote.downvotes", vote_update_message.downvotes)
        .unwrap();
}

fn get_i32s_from_list(conn: &mut Connection, key: &str, start: usize, end: usize) -> Vec<i32> {
    let strings: Vec<String> = conn.lrange(key, start as isize, end as isize).unwrap();
    strings
        .into_iter()
        .map(|s| s.parse::<i32>().unwrap())
        .collect()
}

pub async fn send_updates(
    redis_conn: &mut Connection,
    conn_map: &mut ConnectionMapType,
    offset: Option<(usize, usize, usize)>,
) -> (usize, usize, usize) {
    let post_len = redis_conn.llen("post.id").unwrap();
    let removed_len = redis_conn.llen("removed.id").unwrap();
    let vote_len = redis_conn
        .llen("vote.id")
        .unwrap()
        .min(redis_conn.llen("vote.upvotes").unwrap())
        .min(redis_conn.llen("vote.downvotes").unwrap());

    if let Some((post_offset, removed_offset, vote_offset)) = offset {
        let post_ids: Vec<i32> = get_i32s_from_list(redis_conn, "post.id", post_offset, post_len);

        for post_id in post_ids {
            stream_post_addition(conn_map, post_id).await;
        }

        let post_ids: Vec<i32> =
            get_i32s_from_list(redis_conn, "removed.id", removed_offset, removed_len);

        for post_id in post_ids {
            stream_post_removal(conn_map, post_id).await;
        }

        let post_ids: Vec<i32> = get_i32s_from_list(redis_conn, "vote.id", vote_offset, vote_len);
        let upvotes: Vec<i32> =
            get_i32s_from_list(redis_conn, "vote.upvotes", vote_offset, vote_len);
        let downvotes: Vec<i32> =
            get_i32s_from_list(redis_conn, "vote.downvotes", vote_offset, vote_len);

        for ((post_id, upvotes), downvotes) in post_ids
            .into_iter()
            .zip(upvotes.into_iter())
            .zip(downvotes.into_iter())
        {
            stream_like_data(
                conn_map,
                VoteUpdateMessage::new(post_id, upvotes, downvotes),
            )
            .await;
        }
    }

    (post_len, removed_len, vote_len)
}
