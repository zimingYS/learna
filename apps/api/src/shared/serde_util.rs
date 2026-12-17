use serde::{Deserialize, Deserializer};

/// Distinguish a missing field (`None`) from an explicit JSON `null` (`Some(None)`)
/// when a PATCH body needs nullable-field semantics.
pub fn double_option<'de, T, D>(deserializer: D) -> Result<Option<Option<T>>, D::Error>
where
    T: Deserialize<'de>,
    D: Deserializer<'de>,
{
    Option::<T>::deserialize(deserializer).map(Some)
}
