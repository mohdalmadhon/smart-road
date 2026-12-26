use smart_road::{entity::Entity, manager::*};

#[test]
fn add_entity() {
    let mut manager: EntityManager = EntityManager::new();
    let entity = Entity::new("test_entity".to_string());
    manager.add(EntityTypes::Player, entity);
    
    assert_eq!(manager.get(EntityTypes::Player).len(), 1);
    assert!(manager.get(EntityTypes::Tile).is_empty());
}