use serde::{Deserialize, Deserializer, Serialize};

#[derive(Debug, Deserialize)]
pub struct RegisterRequest {
    pub name: String,
    pub email: String,
    pub password: String,
}

#[derive(Debug, Deserialize)]
pub struct LoginRequest {
    pub email: String,
    pub password: String,
}

#[derive(Debug, Serialize)]
pub struct AuthResponse {
    pub access_token: String,
    pub token_type: &'static str,
    pub expires_in: i64,
}

#[derive(Debug, Deserialize)]
pub struct CreateTaskRequest {
    pub title: String,
    pub description: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct UpdateTaskRequest {
    pub title: Option<String>,
    #[serde(default, deserialize_with = "present_nullable")]
    pub description: Option<Option<String>>,
    pub completed: Option<bool>,
}

fn present_nullable<'de, D>(deserializer: D) -> Result<Option<Option<String>>, D::Error>
where
    D: Deserializer<'de>,
{
    Option::<String>::deserialize(deserializer).map(Some)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn patch_distinguishes_missing_null_and_text() {
        let missing: UpdateTaskRequest = serde_json::from_str("{}").unwrap();
        let clear: UpdateTaskRequest = serde_json::from_str(r#"{"description":null}"#).unwrap();
        let change: UpdateTaskRequest =
            serde_json::from_str(r#"{"description":"new"}"#).unwrap();

        assert_eq!(missing.description, None);
        assert_eq!(clear.description, Some(None));
        assert_eq!(change.description, Some(Some("new".to_string())));
    }

    #[test]
    fn patch_rejects_non_string_description() {
        assert!(serde_json::from_str::<UpdateTaskRequest>(r#"{"description":42}"#).is_err());
    }
}
