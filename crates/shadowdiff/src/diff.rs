use serde_json::Value;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ValueDiff {
    pub path: String,
    pub legacy: Option<Value>,
    pub new: Option<Value>,
}

pub fn diff_values(path: &str, legacy: &Value, new: &Value) -> Vec<ValueDiff> {
    if legacy == new {
        return Vec::new();
    }
    match (legacy, new) {
        (Value::Object(a), Value::Object(b)) => {
            let mut out = Vec::new();
            let mut keys: Vec<&String> = a.keys().chain(b.keys()).collect();
            keys.sort();
            keys.dedup();
            for k in keys {
                let child = format!("{path}.{k}");
                let av = a.get(k);
                let bv = b.get(k);
                match (av, bv) {
                    (Some(av), Some(bv)) => out.extend(diff_values(&child, av, bv)),
                    (av, bv) => out.push(ValueDiff {
                        path: child,
                        legacy: av.cloned(),
                        new: bv.cloned(),
                    }),
                }
            }
            out
        }
        (Value::Array(a), Value::Array(b)) => {
            let mut out = Vec::new();
            let min = a.len().min(b.len());
            for i in 0..min {
                out.extend(diff_values(&format!("{path}[{i}]"), &a[i], &b[i]));
            }
            if a.len() != b.len() {
                out.push(ValueDiff {
                    path: format!("{path}.len"),
                    legacy: Some(Value::from(a.len())),
                    new: Some(Value::from(b.len())),
                });
            }
            out
        }
        _ => vec![ValueDiff {
            path: path.to_string(),
            legacy: Some(legacy.clone()),
            new: Some(new.clone()),
        }],
    }
}
