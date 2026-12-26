use anyhow::{Result, bail};
use quick_xml::Reader;
use quick_xml::events::Event;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value as JsonValue};

#[derive(Debug, Deserialize, Serialize)]
pub struct XmlWrapper(pub serde_json::Value);

pub fn load_xml(xml_str: &[u8]) -> Result<XmlWrapper> {
    let mut reader = Reader::from_reader(xml_str);

    let mut stack = Vec::new();
    let mut current_map = Map::new();
    let mut current_name = String::new();
    let mut buffer = String::new();

    loop {
        match reader.read_event() {
            Ok(Event::Start(e)) => {
                let name = e.name().as_ref().to_string();
                let mut attributes = Map::new();

                for attr in e.attributes() {
                    let attr = attr?;
                    let key = attr.key.as_ref().to_string();
                    let value = attr.value.as_ref().to_string();
                    attributes.insert(format!("@{key}"), parse_value(&value));
                }

                if !attributes.is_empty() {
                    current_map.insert(name.clone(), JsonValue::Object(attributes));
                }

                stack.push((current_map, current_name));
                current_map = Map::new();
                current_name = name;
            }
            Ok(Event::Empty(e)) => {
                // Self-closing tag, e.g. `<name/>` or `<name attr="v"/>`.
                let name = e.name().as_ref().to_string();
                let mut attributes = Map::new();

                for attr in e.attributes() {
                    let attr = attr?;
                    let key = attr.key.as_ref().to_string();
                    let value = attr.value.as_ref().to_string();
                    attributes.insert(format!("@{key}"), parse_value(&value));
                }

                let value = if attributes.is_empty() {
                    JsonValue::Null
                } else {
                    JsonValue::Object(attributes)
                };

                insert_child(&mut current_map, &name, value);
            }
            Ok(Event::Text(e)) => {
                buffer = e.into_inner().into_owned();
            }
            Ok(Event::CData(e)) => {
                buffer = e.as_ref().to_string();
            }
            Ok(Event::End(_)) => {
                let value = if current_map.is_empty() {
                    parse_value(&buffer)
                } else {
                    if !buffer.trim().is_empty() {
                        current_map
                            .insert("#text".to_string(), JsonValue::String(buffer.to_string()));
                    }
                    JsonValue::Object(current_map)
                };

                let (mut parent_map, parent_name) = stack.pop().unwrap();
                insert_child(&mut parent_map, &current_name, value);

                current_map = parent_map;
                current_name = parent_name;
                buffer.clear();
            }
            Ok(Event::Eof) => break,
            Err(e) => return Err(e.into()),
            _ => (),
        }
    }

    if stack.is_empty() && !current_map.is_empty() {
        // unpack root item
        if let Some(root) = current_map.remove("root") {
            // `<root/>` and `<root></root>` should be parsed as Null
            let root = if root.is_null() {
                JsonValue::Object(Map::new())
            } else {
                root
            };
            Ok(XmlWrapper(root))
        } else {
            Ok(XmlWrapper(JsonValue::Object(current_map)))
        }
    } else {
        bail!("Can't read xml");
    }
}

/// Inserts `value` into 'map' with name `name`.
fn insert_child(map: &mut Map<String, JsonValue>, name: &str, value: JsonValue) {
    if !map.contains_key(name) {
        map.insert(name.to_string(), value);
        return;
    }
    if let Some(JsonValue::Array(arr)) = map.get_mut(name) {
        arr.push(value);
        return;
    }
    let old = map.remove(name).unwrap();
    map.insert(name.to_string(), JsonValue::Array(vec![old, value]));
}

fn parse_value(s: &str) -> JsonValue {
    if s.is_empty() {
        return JsonValue::Null;
    }
    if let Ok(b) = s.parse::<bool>() {
        return JsonValue::Bool(b);
    }
    if let Ok(i) = s.parse::<i64>() {
        return JsonValue::Number(i.into());
    }
    if let Ok(f) = s.parse::<f64>()
        && f.is_finite()
    {
        return JsonValue::Number(serde_json::Number::from_f64(f).unwrap());
    }
    JsonValue::String(s.to_string())
}

pub fn json_to_xml(json: &[u8], is_compact: bool) -> Result<Vec<u8>> {
    let xml: JsonValue = serde_json::from_slice(json)?;
    let mut buffer = String::new();
    match &xml {
        JsonValue::Array(items) if !is_compact => {
            for item in items {
                dump_xml(item, &mut buffer, None)?;
                buffer.push('\n');
            }
        }
        _ => dump_xml(&xml, &mut buffer, None)?,
    }
    Ok(buffer.into_bytes())
}

fn dump_xml(value: &JsonValue, xml: &mut String, name: Option<&str>) -> Result<()> {
    match value {
        JsonValue::Object(obj) => {
            let tag_name = name.unwrap_or("root");
            xml.push_str(&format!("<{tag_name}"));

            // Handle attributes
            let mut has_children = false;
            let mut text_content = None;

            for (key, val) in obj {
                if let Some(attr_name) = key.strip_prefix('@') {
                    if let JsonValue::String(attr_val) = val {
                        xml.push_str(&format!(" {}=\"{}\"", attr_name, escape_xml(attr_val)));
                    }
                } else if key == "#text"
                    && let JsonValue::String(text) = val
                {
                    text_content = Some(text);
                }
            }

            xml.push('>');

            // Handle child elements and text content
            for (key, val) in obj {
                if !key.starts_with('@') && key != "#text" {
                    has_children = true;
                    if let JsonValue::Array(arr) = val {
                        for item in arr {
                            dump_xml(item, xml, Some(key))?;
                        }
                    } else {
                        dump_xml(val, xml, Some(key))?;
                    }
                }
            }

            if let Some(text) = text_content {
                xml.push_str(&escape_xml(text));
            } else if !has_children && text_content.is_none() {
                // Self-closing tag if no content
                xml.pop(); // Remove '>'
                xml.push_str("/>");
                return Ok(());
            }

            xml.push_str(&format!("</{tag_name}>"));
        }
        JsonValue::Array(arr) => {
            for item in arr {
                dump_xml(item, xml, name)?;
            }
        }
        JsonValue::String(s) => {
            if let Some(tag_name) = name {
                xml.push_str(&format!("<{}>{}</{}>", tag_name, escape_xml(s), tag_name));
            } else {
                xml.push_str(&escape_xml(s));
            }
        }
        JsonValue::Number(n) => {
            if let Some(tag_name) = name {
                xml.push_str(&format!("<{tag_name}>{n}</{tag_name}>"));
            } else {
                xml.push_str(&n.to_string());
            }
        }
        JsonValue::Bool(b) => {
            if let Some(tag_name) = name {
                xml.push_str(&format!("<{tag_name}>{b}</{tag_name}>"));
            } else {
                xml.push_str(&b.to_string());
            }
        }
        JsonValue::Null => {
            if let Some(tag_name) = name {
                xml.push_str(&format!("<{tag_name}/>"));
            }
        }
    }
    Ok(())
}

fn escape_xml(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&apos;")
}
