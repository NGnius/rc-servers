use serde::{Serialize, Deserialize};

const FILENAME: &str = "cubelist_object_out.json";
type FilenameFormat = crate::common::AssetClass<CubeTypesSerde>;

#[derive(Serialize, Deserialize)]
struct CubeTypesSerde {
    #[serde(rename = "cubeTypes")]
    pub cube_types: Vec<CubeSerde>,
}

pub struct CubeTypes(pub Vec<Cube>);

impl core::convert::From<CubeTypesSerde> for CubeTypes {
    #[inline]
    fn from(value: CubeTypesSerde) -> Self {
        Self(
            value.cube_types.into_iter()
                .map(Cube::from)
                .collect()
        )
    }
}

impl CubeTypes {
    pub fn load(data: impl AsRef<std::path::Path>) -> std::io::Result<Self> {
        let path = data.as_ref().join(crate::common::EXTRACTED_FOLDER).join(FILENAME);
        let mut file = std::io::BufReader::new(std::fs::File::open(&path)?);
        let cubelist: FilenameFormat = serde_json::from_reader(&mut file)?;
        Ok(Self::from(cubelist.properties))
    }
}

#[derive(Serialize, Deserialize)]
struct CubeSerde {
    pub active: u8,
    #[serde(rename = "itemCode")]
    pub item_code: String,
    #[serde(rename = "itemCodeValue")]
    pub item_code_value: u32,
    #[serde(rename = "cubeData")]
    pub cube_data: CubeDataSerde,
    // other fields are ignored
}

pub struct Cube {
    pub active: bool,
    /// hex encoded cube ID
    pub item_code: String,
    // non-hex cube ID
    pub item_code_value: u32,
    pub cube_data: CubeData,
    // other fields are ignored
}

impl core::convert::From<CubeSerde> for Cube {
    #[inline]
    fn from(value: CubeSerde) -> Self {
        Self {
            active: value.active != 0,
            item_code: value.item_code,
            item_code_value: value.item_code_value,
            cube_data: CubeData::from(value.cube_data),
        }
    }
}

#[derive(Serialize, Deserialize)]
struct CubeDataSerde {
    #[serde(rename = "attachablePoints", default)]
    pub attachable_points: Vec<CubeConnectionPointSerde>,
    #[serde(rename = "connectionPoints", default)]
    pub connection_points: Vec<CubeConnectionPointSerde>,
    #[serde(rename = "groundPlacePositionOffset")]
    pub ground_place_position_offset: crate::common::Vector3<f64>,
    #[serde(rename = "occludingFaces")]
    pub occluding_faces: CubeFacesSerde,
    #[serde(rename = "selectableFaces")]
    pub selectable_faces: CubeFacesSerde,
    // other fields are ignored
}

pub struct CubeData {
    pub attachable_points: Vec<CubeConnectionPoint>,
    pub connection_points: Vec<CubeConnectionPoint>,
    pub ground_place_position_offset: crate::common::Vector3<f64>,
    pub occluding_faces: CubeFaces,
    pub selectable_faces: CubeFaces,
}

impl core::convert::From<CubeDataSerde> for CubeData {
    #[inline]
    fn from(value: CubeDataSerde) -> Self {
        Self {
            attachable_points: value.attachable_points.into_iter()
                                .map(CubeConnectionPoint::from)
                                .collect(),
            connection_points: value.connection_points.into_iter()
                                .map(CubeConnectionPoint::from)
                                .collect(),
            ground_place_position_offset: value.ground_place_position_offset,
            occluding_faces: CubeFaces::from(value.occluding_faces),
            selectable_faces: CubeFaces::from(value.selectable_faces),
        }
    }
}

#[derive(Serialize, Deserialize)]
struct CubeConnectionPointSerde {
    pub direction: crate::common::Vector3<f64>,
    pub offset: crate::common::Vector3<f64>,
}

pub struct CubeConnectionPoint {
    pub direction: crate::common::Vector3<f64>,
    pub offset: crate::common::Vector3<f64>,
}

impl core::convert::From<CubeConnectionPointSerde> for CubeConnectionPoint {
    fn from(value: CubeConnectionPointSerde) -> Self {
        Self {
            direction: value.direction,
            offset: value.offset,
        }
    }
}

#[derive(Serialize, Deserialize)]
struct CubeFacesSerde {
    pub back: u8,
    pub down: u8,
    pub front: u8,
    pub left: u8,
    pub right: u8,
    pub up: u8,
}

pub struct CubeFaces {
    pub back: bool,
    pub down: bool,
    pub front: bool,
    pub left: bool,
    pub right: bool,
    pub up: bool,
}

impl core::convert::From<CubeFacesSerde> for CubeFaces {
    #[inline]
    fn from(value: CubeFacesSerde) -> Self {
        Self {
            back: value.back != 0,
            down: value.down != 0,
            front: value.front != 0,
            left: value.left != 0,
            right: value.right != 0,
            up: value.up != 0,
        }
    }
}

#[cfg(test)]
mod test {
    #[allow(unused_imports)]
    use super::*;

    #[cfg(feature = "live_test_data")]
    #[test]
    fn live_load() {
        let data_path = "../data/robocraft";
        let cubelist = CubeTypes::load(&data_path).expect("CubeTypes load failure");
        assert_eq!(cubelist.0.len(), 442);
        assert_eq!(cubelist.0.iter().filter(|x| x.active).count(), 442);
        assert!(cubelist.0.iter().find(|x| x.item_code_value == 1225928721 /* heavy edge */).is_some());
        assert!(cubelist.0.iter().find(|x| x.item_code_value == 3950293873 /* protonium crystal (it's a complex one) */).is_some());
    }
}
