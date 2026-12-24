use std::collections::HashMap;
use crate::entity::Entity;
use std::ops::{Add,Sub};
use crate::components::Sprite;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Vec2 {
    pub x: f32,
    pub y: f32
}

impl Vec2 {
    pub fn new(x: f32, y: f32) -> Self {
        Self {x, y}
    }

    pub fn length(self) -> f32 {
        self.x.hypot(self.y)
    }
}

impl Add for Vec2 {
    type Output = Self;

    fn add(self, other: Self) -> Self {
        Self::new(self.x + other.x, self.y + other.y)
    }
}

impl Sub for Vec2 {
    type Output = Self;

    fn sub(self, other: Self) -> Self {
        Self::new(self.x - other.x, self.y - other.y)
    }
}

pub struct Position(pub Vec2);

pub struct World<T> {
    pub positions: HashMap<Entity<T>, Position>,
    pub animations: HashMap<Entity<T>,Sprite>
}