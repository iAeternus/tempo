use anyhow::Result;

use serde::{Serialize, de::DeserializeOwned};

pub fn encode<T>(value: &T) -> Result<Vec<u8>>
where
    T: Serialize,
{
    Ok(serde_json::to_vec(value)?)
}

pub fn decode<T>(data: &[u8]) -> Result<T>
where
    T: DeserializeOwned,
{
    Ok(serde_json::from_slice(data)?)
}
