use crate::components::Vec2;

type UUID = String;

pub struct Entity<T> {
    pub id: UUID,
    pub dim: Dimensions,
    pub components: Vec<T>,
}

pub struct Dimensions(pub Vec2);

impl<T> Entity<T> {
    pub fn new(id: UUID) -> Self {
        Self{
            id,
            dim: Dimensions(Vec2 { x: 0.0, y: 0.0 }),
            components: Vec::new()
        }
    }

    pub fn add(&mut self, component: T) {
        self.components.push(component);
    }
}
