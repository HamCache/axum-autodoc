use crate::domain::{Issue, ValidationError};
use std::fmt::Write as _;
use validator::{Validate, ValidationErrors, ValidationErrorsKind};

const WHOLE_STRUCT: &str = "__all__";
const WHOLE_LIST: &str = "_tmp_validator";
const RULE_SETTINGS: [&str; 6] = [
    "min",
    "max",
    "equal",
    "exclusive_min",
    "exclusive_max",
    "needle",
];

pub fn validate<T: Validate>(value: T) -> Result<T, ValidationError> {
    match value.validate() {
        Ok(()) => Ok(value),
        Err(errors) => {
            let mut issues = Vec::new();
            collect(&errors, "", &mut issues);
            Err(ValidationError { issues })
        }
    }
}

fn collect(errors: &ValidationErrors, parent: &str, issues: &mut Vec<Issue>) {
    let mut fields: Vec<_> = errors.errors().iter().collect();
    fields.sort_unstable_by_key(|(name, _)| plain_name(name));
    for (name, kind) in fields {
        let path = path_of(parent, name);
        match kind {
            ValidationErrorsKind::Struct(inner) => collect(inner, &path, issues),
            ValidationErrorsKind::List(items) => {
                for (index, inner) in items {
                    collect(inner, &format!("{path}[{index}]"), issues);
                }
            }
            ValidationErrorsKind::Field(failed) => {
                issues.extend(failed.iter().map(|rule| Issue {
                    path: path.clone(),
                    message: message_of(rule),
                }));
            }
        }
    }
}

fn path_of(parent: &str, name: &str) -> String {
    match (parent, plain_name(name)) {
        (_, WHOLE_STRUCT | WHOLE_LIST) => parent.to_string(),
        ("", name) => name.to_string(),
        (_, name) => format!("{parent}.{name}"),
    }
}

fn plain_name(name: &str) -> &str {
    name.strip_prefix("r#").unwrap_or(name)
}

fn message_of(rule: &validator::ValidationError) -> String {
    if let Some(message) = &rule.message {
        return message.to_string();
    }
    let mut settings = String::new();
    for name in RULE_SETTINGS {
        if let Some(value) = rule.params.get(name) {
            let separator = if settings.is_empty() { "" } else { ", " };
            let _ = write!(settings, "{separator}{name}: {value}");
        }
    }
    if settings.is_empty() {
        rule.code.to_string()
    } else {
        format!("{} ({settings})", rule.code)
    }
}
