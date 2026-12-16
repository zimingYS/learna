use uuid::Uuid;

/// Generate a time-ordered UUIDv7 identifier.
pub fn new_id() -> Uuid {
    Uuid::now_v7()
}
