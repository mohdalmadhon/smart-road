use uuid::Uuid;

pub fn generate_uuid() -> Uuid {
    let uuid: Uuid = Uuid::new_v4();
    uuid
}