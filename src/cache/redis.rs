use redis::AsyncCommands;
use std::time::Duration;
use tokio::time::timeout;

pub type RedisResult<T> = Result<T, Box<dyn std::error::Error + Send + Sync>>;

pub async fn cache_get<T>(
    client: &redis::Client,
    key: &str,
) -> RedisResult<Option<T>>
where
    T: serde::de::DeserializeOwned,
{
    let mut conn = timeout(
        Duration::from_secs(2),
        client.get_multiplexed_async_connection(),
    )
    .await??;

    let cached: Option<String> = conn.get(key).await?;

    Ok(match cached {
        Some(json) => Some(serde_json::from_str(&json)?),
        None => None,
    })
}

pub async fn cache_set<T>(
    client: &redis::Client,
    key: &str,
    value: &T,
    ttl_secs: usize,
) -> RedisResult<()>
where
    T: serde::Serialize,
{
    let mut conn = timeout(
        Duration::from_secs(2),
        client.get_multiplexed_async_connection(),
    )
    .await??;

    let json = serde_json::to_string(value)?;
    
    let _: () = conn.set_ex(key, json, ttl_secs).await?;

    Ok(())
}