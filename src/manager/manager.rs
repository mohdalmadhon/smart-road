use std::collections::{HashMap, HashSet};

use crate::entity::Entity;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum EntityTypes {
    Tile,
    Player,
}

pub struct EntityManager {
    pub entities: HashMap<EntityTypes, Vec<Box<Entity>>>,
    pub to_add: HashMap<EntityTypes, Vec<Box<Entity>>>,
    pub to_remove: HashSet<uuid::Uuid>,
}

impl EntityManager {
    pub fn new() -> Self {
        Self {
            entities: HashMap::new(),
            to_add: HashMap::new(),
            to_remove: HashSet::new(),
        }
    }

    pub fn add(&mut self, entity_type: EntityTypes, entity: Entity) -> uuid::Uuid {
        let id = entity.id.clone();
        self.to_add
            .entry(entity_type)
            .or_default()
            .push(Box::new(entity));
        id
    }

    pub fn get(&self, entity_type: EntityTypes) -> &[Box<Entity>] {
        self.entities
            .get(&entity_type)
            .map_or(&[], |list| list.as_slice())
    }

    pub fn remove(&mut self, id: uuid::Uuid) {
        self.to_remove.insert(id);
    }

    pub fn get_mut(&mut self, entity_type: EntityTypes) -> &mut [Box<Entity>] {
        self.entities.entry(entity_type).or_default()
    }

    pub fn update(&mut self) {
        for (t, vec) in &mut self.to_add {
            self.entities.entry(*t).or_default().append(vec);
        }

        if !self.to_remove.is_empty() {
            for vec in self.entities.values_mut() {
                vec.retain(|e| !self.to_remove.contains(&e.id));
            }
        }

        self.to_add.drain();
        self.to_remove.drain();
    }
}
