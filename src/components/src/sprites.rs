use std::collections::HashMap;

pub struct Sprite {
    pub path: String,
    pub states: HashMap<String, animates_state>,
    pub current_state: sprite_state
}

#[derive(Clone, Copy)]
pub struct animates_state {
    pub row: u32,
    pub start_frame: u32,
    pub end_frame: u32,
    pub frame_time: u32,
    pub offset: u32
}

pub struct sprite_state {
    pub state: animates_state,
    pub current_frame: u32,
    pub timer: u32
}