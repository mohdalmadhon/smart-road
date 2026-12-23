use std::collections::HashMap;

type ID = String;

pub struct Entity {
    pub id: ID,
    pub dim: Dimensions
}

pub struct Dimensions {
    pub height: u32,
    pub width: u32 
}

