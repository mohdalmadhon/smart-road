use crate::manager::EntityManager;
use sdl2::EventPump;
use sdl2::render::Canvas;
use sdl2::video::Window;

pub struct Game {
    pub manager: EntityManager,
    pub events: EventPump,
    pub canvas: Canvas<Window>,
}