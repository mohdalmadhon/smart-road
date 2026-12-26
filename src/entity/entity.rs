use std::any::{Any, TypeId};
use std::collections::HashMap;

use uuid::Uuid;

use crate::components::Vec2;

type UUID = String;

pub struct Entity {
    pub id: uuid::Uuid,
    pub dim: Dimensions,
    pub components: HashMap<TypeId, Box<dyn Any>>,
}

pub struct Dimensions(pub Vec2);

impl Entity {
    pub fn new() -> Self {
        Self {
            id: Uuid::new_v4(),
            dim: Dimensions(Vec2 { x: 0.0, y: 0.0 }),
            components: HashMap::new(),
        }
    }

    pub fn add<T: Any>(&mut self, component: T) {
        self.components
            .insert(TypeId::of::<T>(), Box::new(component));
    }
}
