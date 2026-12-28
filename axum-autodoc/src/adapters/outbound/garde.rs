use crate::domain::{Issue, ValidationError};
use garde::Validate;

pub fn validate<T>(value: T) -> Result<T, ValidationError>
where
    T: Validate,
    T::Context: Default,
{
    match value.validate() {
        Ok(()) => Ok(value),
        Err(report) => Err(ValidationError {
            issues: report
                .iter()
                .map(|(path, error)| Issue {
                    path: plain_path(&path.to_string()),
                    message: error.message().to_string(),
                })
                .collect(),
        }),
    }
}

fn plain_path(path: &str) -> String {
    path.strip_prefix("r#").unwrap_or(path).replace(".r#", ".")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Validate)]
    struct Signup {
        #[garde(length(min = 3))]
        name: String,
    }

    #[test]
    fn passes_valid_values_through() {
        let signup = validate(Signup { name: "ann".into() }).unwrap();
        assert_eq!(signup.name, "ann");
    }

    #[test]
    fn collects_issues() {
        let error = validate(Signup { name: "a".into() }).err().unwrap();
        assert_eq!(error.issues.len(), 1);
        assert_eq!(error.issues[0].path, "name");
    }
}
