use smart_road::{entity::Entity, manager::*};

#[test]
fn add_entity() {
    let mut manager: EntityManager = EntityManager::new();
    let entity = Entity::new();
    _ = manager.add(EntityTypes::Player, entity);
    
    assert_eq!(manager.entities.len(), 0);

    manager.update();

    assert_eq!(manager.entities.len(), 1);
    assert_eq!(manager.to_add.len(), 0);
    assert!(manager.get(EntityTypes::Tile).is_empty());
}

#[test]
fn remove_entity() {
    let mut manager: EntityManager = EntityManager::new();

    let entity = Entity::new();
    let id = manager.add(EntityTypes::Player, entity);

    manager.update();
    manager.remove(id);
    assert_eq!(manager.get(EntityTypes::Player).len(), 1);

    manager.update();
    assert_eq!(manager.get(EntityTypes::Player).len(), 0);
}
