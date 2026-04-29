use computer_use_core::{ErrorBody, ErrorCode};
use serde_json::{Value, json};

const SKILLS: &[(&str, &str)] = &[
    ("core", include_str!("../../skills/core.md")),
    ("textedit", include_str!("../../skills/textedit.md")),
    ("calculator", include_str!("../../skills/calculator.md")),
];

pub(crate) fn list() -> Value {
    json!({
        "skills": SKILLS.iter().map(|(name, content)| json!({
            "name": name,
            "bytes": content.len()
        })).collect::<Vec<_>>()
    })
}

pub(crate) fn get(name: &str) -> Result<Value, ErrorBody> {
    SKILLS
        .iter()
        .find(|(candidate, _)| *candidate == name)
        .map(|(skill_name, content)| json!({ "name": skill_name, "content": content }))
        .ok_or_else(|| {
            ErrorBody::new(
                ErrorCode::InvalidArguments,
                format!("unknown skill: {name}"),
            )
            .with_recovery("Run `computer-use skills list` to see bundled skills.")
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn core_skill_is_available() {
        let value = get("core").expect("core skill");
        assert!(
            value["content"]
                .as_str()
                .is_some_and(|text| text.contains("snapshot"))
        );
    }
}
