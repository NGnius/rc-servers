use serde::{Serialize, Deserialize};

#[derive(Serialize, Deserialize)]
pub struct Vector3<T> {
    pub x: T,
    pub y: T,
    pub z: T,
}
