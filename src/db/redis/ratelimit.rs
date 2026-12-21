use crate::{api::AppError, db::redis::RedisKey};
use fred::{
    clients::Pool,
    interfaces::{KeysInterface, TransactionInterface},
    types::ExpireOptions,
};
use std::net::IpAddr;

pub struct RateLimit {
    key: String,
}

const UPPER_LIMIT: usize = 1024;
const LOWER_LIMIT: usize = 512;

const ONE_MINUTE_AS_SEC: i64 = 60;
const FIVE_MINUTES_AS_SEC: i64 = ONE_MINUTE_AS_SEC * 5;

impl RateLimit {
    pub fn new(ip: IpAddr) -> Self {
        Self {
            key: RedisKey::RateLimit(ip).to_string(),
        }
    }

    /// Check if request has been rate limited, always increases the current value of the given rate limit
    pub async fn check(&self, redis: &Pool) -> Result<(), AppError> {
        let transaction = redis.multi();
        let _: () = transaction.incr(&self.key).await?;
        let _: () = transaction
            .expire(&self.key, ONE_MINUTE_AS_SEC, Some(ExpireOptions::NX))
            .await?;
        let _: () = transaction.ttl(&self.key).await?;
        let (value, _, ttl): (usize, i64, i64) = transaction.exec(false).await?;
        let count = value.saturating_sub(1);

        if count >= UPPER_LIMIT {
            // Only show the count if is multiple of the upper limit
            if count % UPPER_LIMIT == 0 {
                tracing::info!("{} - {count}", self.key);
            }
            redis
                .expire::<(), &str>(&self.key, FIVE_MINUTES_AS_SEC, None)
                .await?;
            return Err(AppError::RateLimited(FIVE_MINUTES_AS_SEC));
        }
        if count > LOWER_LIMIT {
            return Err(AppError::RateLimited(ttl));
        }
        if count == LOWER_LIMIT {
            redis
                .expire::<i64, &String>(&self.key, ONE_MINUTE_AS_SEC, None)
                .await?;
            return Err(AppError::RateLimited(ONE_MINUTE_AS_SEC));
        }
        Ok(())
    }
}
