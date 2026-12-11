use std::collections::VecDeque;

pub type Entity = u32;
pub type EntitySignature = u32;
pub type ComponentType = u8;

pub struct EntityManager {
    entities: u32,
    signatures: Vec<EntitySignature>,
    available: VecDeque<Entity>,
}

impl EntityManager {
    pub fn new() -> Self {
        Self {
            entities: 0,
            signatures: vec![0; 1100],
            available: (0..=1100).collect(),
        }
    }

    pub fn create_entity(&mut self) -> Entity {
        if let Some(id) = self.available.pop_front() {
            self.entities += 1;
            return id;
        }
        0
    }

    pub fn destroy_entity(&mut self, id: Entity) {
        if let Some(value) = self.signatures.get_mut(id as usize) {
            *value = 0;
        }

        self.available.push_back(id);
        self.entities -= 1;
    }

    pub fn update_signature(
        &mut self,
        id: Entity,
        component_type: ComponentType,
    ) -> Option<EntitySignature> {
        if let Some(value) = self.signatures.get_mut(id as usize) {
            *value = *value ^ (1 << component_type);
            Some(*value)
        } else {
            None
        }
    }

    pub fn alive_entities(&self) -> u32 {
        self.entities
    }

    pub fn is_alive(&self, id: Entity) -> bool {
        if id >= self.entities || self.available.contains(&id) {
            return false;
        }
        true
    }
}
