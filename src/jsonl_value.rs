use anyhow::{Result, bail};
use serde::{Deserialize, Serialize};
use serde_json::Value as JsonValue;

#[derive(Debug, Serialize, Deserialize)]
#[serde(transparent)]
pub struct JsonlWrapper {
    pub items: Vec<JsonValue>,
}

pub fn load_jsonl(bytes: &[u8]) -> Result<JsonlWrapper> {
    let mut items = vec![];

    let lines = std::str::from_utf8(bytes)?.lines();
    for line in lines {
        let item = serde_json::from_str(line)?;
        items.push(item);
    }

    Ok(JsonlWrapper { items })
}

pub fn json_to_jsonl(json: &[u8]) -> Result<Vec<u8>> {
    let json: JsonValue = serde_json::from_slice(json)?;
    if let JsonValue::Array(items) = json {
        let mut buffer = String::new();
        for item in items {
            let s = serde_json::to_string(&item)?;
            buffer.push_str(&s);
            buffer.push('\n');
        }
        Ok(buffer.into_bytes())
    } else {
        bail!("Invalid json format for jsonl conversion. Expected root Array of items.")
    }
}
