use serde::{Deserialize, Deserializer};

/// 自定义反序列化器，支持Unix时间戳（毫秒）或ISO 8601字符串
pub fn deserialize_timestamp<'de, D>(deserializer: D) -> Result<u64, D::Error>
where
    D: Deserializer<'de>,
{
    #[derive(Deserialize)]
    #[serde(untagged)]
    enum TimestampValue {
        Number(u64),
        String(String),
    }

    match TimestampValue::deserialize(deserializer)? {
        TimestampValue::Number(ts) => Ok(ts),
        TimestampValue::String(iso_str) => {
            // 尝试解析ISO 8601格式
            if let Ok(dt) = chrono::DateTime::parse_from_rfc3339(&iso_str) {
                let millis = dt.timestamp() as u64 * 1000 + dt.timestamp_subsec_millis() as u64;
                Ok(millis)
            } else {
                Err(serde::de::Error::custom("Invalid timestamp format"))
            }
        }
    }
}

/// 自定义反序列化器，支持Unix时间戳（毫秒）或ISO 8601字符串，可为None
pub fn deserialize_optional_timestamp<'de, D>(deserializer: D) -> Result<Option<u64>, D::Error>
where
    D: Deserializer<'de>,
{
    #[derive(Deserialize)]
    #[serde(untagged)]
    enum TimestampValue {
        Number(u64),
        String(String),
        Null,
    }

    match TimestampValue::deserialize(deserializer)? {
        TimestampValue::Number(ts) => Ok(Some(ts)),
        TimestampValue::String(iso_str) => {
            if let Ok(dt) = chrono::DateTime::parse_from_rfc3339(&iso_str) {
                let millis = dt.timestamp() as u64 * 1000 + dt.timestamp_subsec_millis() as u64;
                Ok(Some(millis))
            } else {
                Err(serde::de::Error::custom("Invalid timestamp format"))
            }
        }
        TimestampValue::Null => Ok(None),
    }
}
