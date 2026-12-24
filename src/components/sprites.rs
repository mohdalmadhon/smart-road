use std::collections::HashMap;

pub struct Sprite {
    pub path: String,
    pub states: HashMap<String, AnimationState>,
    pub current_state: SpriteState
}

#[derive(Clone, Copy)]
pub struct AnimationState {
    pub row: u32,
    pub start_frame: u32,
    pub end_frame: u32,
    pub frame_time: u32,
    pub offset: u32
}

pub struct SpriteState {
    pub state: AnimationState,
    pub current_frame: u32,
    pub timer: u32
}