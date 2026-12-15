//! Safe edits to a JSON config file that another program owns.
//!
//! Only the keys in the patch change. Everything else, including key order
//! and keys Configy knows nothing about, stays as its owner wrote it.

use std::{fs, io, path::Path, thread, time::Duration};

use serde_json::{Map, Value};

/// Read a JSON object. A missing file is an empty config. A broken file is an
/// error, because writing over it would lose whatever is in it.
pub fn read(file: &Path) -> Result<Map<String, Value>, String> {
    let text = match fs::read_to_string(file) {
        Ok(text) => text,
        Err(err) if err.kind() == io::ErrorKind::NotFound => return Ok(Map::new()),
        Err(err) => return Err(format!("Couldn't read {} ({err}).", file.display())),
    };
    match serde_json::from_str(text.trim_start_matches('\u{feff}')) {
        Ok(Value::Object(map)) => Ok(map),
        Ok(_) => Err(format!("{} isn't a JSON object. Fix it first.", file.display())),
        Err(err) => Err(format!("{} isn't valid JSON ({err}). Fix it first.", file.display())),
    }
}

/// JSON merge patch: objects merge, `null` removes a key, the rest replaces.
pub fn merge(target: &mut Map<String, Value>, patch: &Map<String, Value>) {
    for (key, change) in patch {
        match change {
            Value::Null => {
                target.shift_remove(key);
            }
            Value::Object(change) => {
                let slot = target.entry(key.clone()).or_insert_with(|| Value::Object(Map::new()));
                if !slot.is_object() {
                    *slot = Value::Object(Map::new());
                }
                if let Value::Object(inner) = slot {
                    merge(inner, change);
                }
            }
            other => {
                target.insert(key.clone(), other.clone());
            }
        }
    }
}

pub fn patch(file: &Path, change: &Map<String, Value>) -> Result<(), String> {
    let mut config = read(file)?;
    merge(&mut config, change);
    write(file, &config)
}

/// Write to a temporary file, then swap it in, so a reader never sees half a file.
pub fn write(file: &Path, config: &Map<String, Value>) -> Result<(), String> {
    let fail = |err: io::Error| format!("Couldn't save {} ({err}).", file.display());
    if let Some(dir) = file.parent() {
        fs::create_dir_all(dir).map_err(fail)?;
    }
    let mut json = serde_json::to_string_pretty(config).map_err(|err| err.to_string())?;
    json.push('\n');
    let tmp = file.with_extension("json.configy-tmp");
    fs::write(&tmp, json).map_err(fail)?;
    // The owner may have the file open for a moment; Windows then refuses the swap.
    let mut tries = 0;
    loop {
        match fs::rename(&tmp, file) {
            Ok(()) => return Ok(()),
            Err(_) if tries < 10 => {
                tries += 1;
                thread::sleep(Duration::from_millis(40));
            }
            Err(err) => {
                let _ = fs::remove_file(&tmp);
                return Err(fail(err));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    use std::path::PathBuf;

    fn temp(name: &str, content: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("configy-test-{}-{name}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        let file = dir.join("config.json");
        fs::write(&file, content).unwrap();
        file
    }

    fn object(value: Value) -> Map<String, Value> {
        value.as_object().unwrap().clone()
    }

    #[test]
    fn keeps_other_keys_and_their_order() {
        let file = temp("order", r#"{"zeta":1,"clientId":"42","nested":{"keep":true,"text":"a"},"alpha":2}"#);
        patch(&file, &object(json!({"nested":{"text":"b"},"zeta":9,"new":true}))).unwrap();
        let saved = read(&file).unwrap();
        assert_eq!(saved.keys().collect::<Vec<_>>(), ["zeta", "clientId", "nested", "alpha", "new"]);
        assert_eq!(saved["nested"], json!({"keep":true,"text":"b"}));
        assert_eq!(saved["zeta"], 9);
    }

    #[test]
    fn null_removes_and_arrays_replace() {
        let file = temp("null", r#"{"a":1,"list":[1,2,3],"b":2}"#);
        patch(&file, &object(json!({"a":null,"list":[]}))).unwrap();
        assert_eq!(Value::Object(read(&file).unwrap()), json!({"list":[],"b":2}));
    }

    #[test]
    fn accepts_a_bom() {
        let file = temp("bom", "\u{feff}{\"a\":1}");
        patch(&file, &object(json!({"b":2}))).unwrap();
        assert_eq!(Value::Object(read(&file).unwrap()), json!({"a":1,"b":2}));
    }

    #[test]
    fn never_overwrites_broken_json() {
        let file = temp("broken", r#"{"a":1,"#);
        assert!(patch(&file, &object(json!({"b":2}))).is_err());
        assert_eq!(fs::read_to_string(&file).unwrap(), r#"{"a":1,"#);
    }
}
