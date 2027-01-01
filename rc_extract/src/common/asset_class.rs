use serde::{Serialize, Deserialize};

/// Root JSON object as dumped by unity-asset-cli v0.4.0
#[derive(Serialize, Deserialize)]
pub struct AssetClass<P> {
    pub class: String,
    pub class_id: u64,
    pub path_id: u64,
    pub properties: P,
}
