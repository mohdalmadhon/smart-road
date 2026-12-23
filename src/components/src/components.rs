use std::collections::HashMap;
use entity::Entity;
use sprites::Sprite;

pub struct Position {
    pub x: i32,
    pub y: i32
}

pub struct World {
    pub Positions: HashMap<Entity, Position>,
    pub Animations: HashMap<Entity,Sprite>
}