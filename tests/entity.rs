use smart_road::components::{Position, Vec2};
use smart_road::entity::Entity;

#[test]
fn create_entity() {
    let entity: Entity<Position> = Entity::new("test_entity".to_string());

    assert_eq!(entity.id, "test_entity");
    assert!(entity.components.is_empty());
}

#[test]
fn add_component() {
    let mut entity = Entity::new("test_entity".to_string());
    entity.add(Position(Vec2 { x: 1.1, y: 2.2 }));

    assert_eq!(entity.components.len(), 1);
}