pub mod antigravity;
pub mod claude;
pub mod codex;
pub mod copilot;
pub mod cursor;
pub mod custom;
pub mod gemini;
pub mod generic;

use serde_json::Value;

use crate::model::{Lang, StepItem, StepStatus};
use crate::platform::clip_str;

pub(crate) fn clean_json_str(v: Option<&Value>) -> String {
    let Some(val) = v else {
        return String::new();
    };
    if let Some(s) = val.as_str() {
        let trimmed = s.trim();
        if ((trimmed.starts_with('"') && trimmed.ends_with('"'))
            || trimmed.starts_with('{')
            || trimmed.starts_with('['))
            && let Ok(Value::String(inner)) = serde_json::from_str::<Value>(trimmed)
        {
            return inner.trim().to_string();
        }
        return trimmed.trim_matches('"').trim().to_string();
    }
    val.to_string().trim_matches('"').trim().to_string()
}

pub(crate) fn normalize_steps(
    val: Option<&Value>,
    title_key: &str,
) -> (Vec<StepItem>, usize, usize, String) {
    let Some(v) = val else {
        return (Vec::new(), 0, 0, String::new());
    };
    let parsed_owned;
    let arr = if let Some(a) = v.as_array() {
        a
    } else if let Some(s) = v.as_str() {
        if let Ok(Value::Array(a)) = serde_json::from_str::<Value>(s) {
            parsed_owned = a;
            &parsed_owned
        } else {
            return (Vec::new(), 0, 0, String::new());
        }
    } else {
        return (Vec::new(), 0, 0, String::new());
    };

    let mut out = Vec::new();
    let mut done = 0usize;
    let mut current = String::new();

    for item in arr {
        let Some(obj) = item.as_object() else {
            continue;
        };
        let t = clean_json_str(
            obj.get(title_key)
                .or_else(|| obj.get("content"))
                .or_else(|| obj.get("title")),
        );
        if t.is_empty() {
            continue;
        }
        let st_raw = clean_json_str(obj.get("status")).to_ascii_lowercase();
        let status = match st_raw.as_str() {
            "done" | "completed" => {
                done += 1;
                StepStatus::Done
            }
            "in_progress" => {
                if current.is_empty() {
                    current = t.clone();
                }
                StepStatus::InProgress
            }
            "skipped" => StepStatus::Skipped,
            "failed" => StepStatus::Failed,
            _ => StepStatus::Pending,
        };
        out.push(StepItem {
            title: clip_str(&t, 56),
            status,
        });
    }

    let total = out.len();
    let peek = if out.len() > 4 {
        if let Some(idx) = out.iter().position(|s| s.status == StepStatus::InProgress) {
            let start = idx.saturating_sub(1).min(out.len() - 4);
            out[start..start + 4].to_vec()
        } else {
            out[out.len() - 4..].to_vec()
        }
    } else {
        out
    };
    (peek, done, total, current)
}

pub(crate) fn tr_ready(lang: Lang) -> &'static str {
    match lang {
        Lang::En => "Ready · waiting for prompt",
        Lang::PtBr => "Pronto · aguardando pedido",
    }
}
