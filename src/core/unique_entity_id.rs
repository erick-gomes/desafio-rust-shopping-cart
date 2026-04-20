use uuid::Uuid;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UniqueEntityId {
    value: String,
}

impl UniqueEntityId {
    pub fn new(value: Option<String>) -> Self {
        Self {
            value: value.unwrap_or_else(|| Uuid::new_v4().to_string()),
        }
    }

    pub fn value(&self) -> &str {
        &self.value
    }
}
