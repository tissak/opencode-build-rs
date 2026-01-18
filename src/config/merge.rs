pub fn merge_configurations(configs: &[serde_jsonc::Value]) -> anyhow::Result<serde_jsonc::Value> {
    let mut merged = serde_jsonc::Value::Object(serde_jsonc::Map::new());

    for config in configs {
        merged = deep_merge(merged, config)?;
    }

    Ok(merged)
}

fn deep_merge(
    base: serde_jsonc::Value,
    override_val: &serde_jsonc::Value,
) -> anyhow::Result<serde_jsonc::Value> {
    match (base, override_val) {
        (serde_jsonc::Value::Object(mut base_map), serde_jsonc::Value::Object(override_map)) => {
            for (key, override_value) in override_map {
                if let Some(base_value) = base_map.get_mut(key) {
                    *base_value = deep_merge(base_value.clone(), override_value)?;
                } else {
                    base_map.insert(key.clone(), override_value.clone());
                }
            }
            Ok(serde_jsonc::Value::Object(base_map))
        }
        (serde_jsonc::Value::Array(mut base_arr), serde_jsonc::Value::Array(override_arr)) => {
            for item in override_arr {
                base_arr.push(item.clone());
            }
            Ok(serde_jsonc::Value::Array(base_arr))
        }
        (base_val, override_val) => {
            if &base_val == override_val {
                Ok(base_val)
            } else {
                Err(anyhow::anyhow!(
                    "Conflict: cannot merge different values: {:?} vs {:?}",
                    base_val,
                    override_val
                ))
            }
        }
    }
}
