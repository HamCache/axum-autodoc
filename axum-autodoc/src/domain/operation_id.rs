use super::primitives::Method;

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct OperationId(String);

impl OperationId {
    pub fn from_handler(type_name: &str) -> Option<Self> {
        let path = type_name.split('<').next()?;
        let name = path.rsplit("::").next()?;
        let valid = !name.is_empty()
            && name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
            && !name.starts_with(|c: char| c.is_ascii_digit());
        valid.then(|| Self(name.to_string()))
    }

    pub fn from_route(method: Method, template: &str) -> Self {
        let mut id = method.as_str().to_string();
        for segment in template.split('/').filter(|s| !s.is_empty()) {
            match segment.strip_prefix('{').and_then(|s| s.strip_suffix('}')) {
                Some(param) => {
                    id.push_str("By");
                    id.push_str(&pascal(param));
                }
                None => id.push_str(&pascal(segment)),
            }
        }
        Self(id)
    }

    pub fn from_webhook(name: &str) -> Self {
        let name = pascal(name);
        let mut chars = name.chars();
        match chars.next() {
            Some(first) if first.is_ascii_alphabetic() => {
                Self(first.to_ascii_lowercase().to_string() + chars.as_str())
            }
            _ => Self(format!("webhook{name}")),
        }
    }

    pub fn custom(id: &str) -> Self {
        Self(id.to_string())
    }

    #[must_use]
    pub fn with_suffix(&self, suffix: usize) -> Self {
        Self(format!("{}{suffix}", self.0))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }

    pub fn summary(&self) -> String {
        in_words(&self.0, |c| matches!(c, '_' | '-'))
    }
}

pub fn webhook_summary(name: &str) -> String {
    in_words(name, |c| c.is_ascii() && !c.is_ascii_alphanumeric())
}

fn in_words(text: &str, separates: impl Fn(char) -> bool) -> String {
    let mut words: Vec<String> = Vec::new();
    for part in text.split(separates).filter(|p| !p.is_empty()) {
        let mut word = String::new();
        for c in part.chars() {
            if c.is_ascii_uppercase() && !word.is_empty() {
                words.push(std::mem::take(&mut word));
            }
            word.push(c.to_ascii_lowercase());
        }
        words.push(word);
    }
    let sentence = words.join(" ");
    let mut chars = sentence.chars();
    chars.next().map_or_else(String::new, |first| {
        first.to_ascii_uppercase().to_string() + chars.as_str()
    })
}

fn pascal(text: &str) -> String {
    text.split(|c: char| !c.is_ascii_alphanumeric())
        .filter(|w| !w.is_empty())
        .map(|w| {
            let mut chars = w.chars();
            match chars.next() {
                Some(first) => first.to_ascii_uppercase().to_string() + chars.as_str(),
                None => String::new(),
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn uses_function_name() {
        let id = OperationId::from_handler("my_app::users::find_user");
        assert_eq!(id.map(|i| i.0), Some("find_user".to_string()));
    }

    #[test]
    fn strips_generic_arguments() {
        let id = OperationId::from_handler("app::search<app::InMemory>");
        assert_eq!(id.map(|i| i.0), Some("search".to_string()));
    }

    #[test]
    fn turns_webhook_names_into_ids() {
        let id = |name| OperationId::from_webhook(name).0;
        assert_eq!(id("user.created"), "userCreated");
        assert_eq!(id("userCreated"), "userCreated");
        assert_eq!(id("order-paid_v2"), "orderPaidV2");
        assert_eq!(id("2fa.enabled"), "webhook2faEnabled");
        assert_eq!(id("สร้าง"), "webhook");
    }

    #[test]
    fn turns_names_into_summaries() {
        assert_eq!(OperationId::custom("list_users").summary(), "List users");
        assert_eq!(OperationId::custom("purgeUsers").summary(), "Purge users");
        assert_eq!(
            OperationId::custom("getUsersById").summary(),
            "Get users by id"
        );
        assert_eq!(OperationId::custom("list-users").summary(), "List users");
    }

    #[test]
    fn turns_webhook_names_into_summaries() {
        assert_eq!(webhook_summary("user.created"), "User created");
        assert_eq!(webhook_summary("userCreated"), "User created");
        assert_eq!(webhook_summary("order-paid_v2"), "Order paid v2");
        assert_eq!(webhook_summary("2fa.enabled"), "2fa enabled");
        assert_eq!(webhook_summary("สร้าง.แล้ว"), "สร้าง แล้ว");
    }

    #[test]
    fn rejects_closures() {
        assert_eq!(OperationId::from_handler("my_app::main::{{closure}}"), None);
    }

    #[test]
    fn derives_from_route() {
        let id = OperationId::from_route(Method::Get, "/users/{user_id}/blog-posts");
        assert_eq!(id.as_str(), "getUsersByUserIdBlogPosts");
    }
}
