use crate::core::unique_entity_id::UniqueEntityId;

#[derive(Debug, Clone)]
pub struct Entity<Props> {
    id: UniqueEntityId,
    props: Props,
}

impl<Props> Entity<Props> {
    pub fn new(props: Props, id: Option<UniqueEntityId>) -> Self {
        Self {
            id: id.unwrap_or_else(|| UniqueEntityId::new(None)),
            props,
        }
    }

    pub fn id(&self) -> &UniqueEntityId {
        &self.id
    }

    pub fn props(&self) -> &Props {
        &self.props
    }
}

impl<Props> PartialEq for Entity<Props> {
    fn eq(&self, other: &Self) -> bool {
        self.id == other.id
    }
}

impl<Props> Eq for Entity<Props> {}
