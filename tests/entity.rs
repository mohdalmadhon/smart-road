use smart_road::components::{Position, Vec2};
use smart_road::entity::{Entity, Dimensions};

#[test]
fn create_entity() {
    let entity: Entity = Entity::new();

    assert!(!entity.id.is_nil());
    assert!(entity.components.is_empty());
}

#[test]
fn add_component() {
    let mut e: Entity = Entity::new();

    e.add(Dimensions(Vec2::new(3.32, 2.0)));
    e.add(Position(Vec2::new(3.3, 2.67)));
    
    assert_eq!(e.components.len(), 2);
}