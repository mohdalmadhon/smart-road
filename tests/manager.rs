use smart_road::{entity::Entity, manager::*};

#[test]
fn add_entity() {
    let mut manager: EntityManager = EntityManager::new();
    let entity = Entity::new();
    manager.add(EntityTypes::Player, entity);
    
    assert_eq!(manager.entities.len(), 0);

    manager.update();

    assert_eq!(manager.entities.len(), 1);
    assert_eq!(manager.to_add.len(), 0);
    assert!(manager.get(EntityTypes::Tile).is_empty());
}

