use smart_road::utils::uuid::generate_uuid;
use std::collections::HashSet;
use uuid::Uuid;

#[test] 
fn uniqe_uuids() {
    let count = 1000;
    let ids: HashSet<Uuid> = (0..count).map(|_| generate_uuid()).collect();

    assert_eq!(ids.len(), count);
}

#[test]
fn generate_uuid_test() {
    let id: Uuid = generate_uuid();

    assert_eq!(id.to_string().len(), 36);
    assert!(!id.to_string().is_empty());
}