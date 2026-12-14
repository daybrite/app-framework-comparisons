//! The Apple tutorial's bundled records are read-only. The two tabs share only
//! the user's edits, keyed by the ID from the JSON, never a filtered row number.
use super::*;
use serde::Deserialize;
use std::sync::OnceLock;

#[derive(Clone, Copy, Deserialize, Debug, PartialEq, Eq)]
pub enum Category {
    Lakes,
    Mountains,
    Rivers,
}

impl Category {
    pub fn title(self) -> LocalizedText {
        match self {
            Self::Lakes => str::lakes(),
            Self::Mountains => str::mountains(),
            Self::Rivers => str::rivers(),
        }
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Landmark {
    pub id: Id,
    pub name: String,
    pub category: Category,
    pub is_favorite: bool,
    pub is_featured: bool,
    pub park: String,
    pub state: String,
    pub description: String,
    pub coordinates: Location,
    image_name: Photo,
}
#[derive(Deserialize)]
pub struct Location {
    pub latitude: f64,
    pub longitude: f64,
}

macro_rules! photos {
    ($($id:ident => $name:ident),*) => {
        #[derive(Deserialize)]
        #[serde(rename_all = "lowercase")]
        enum Photo { $($id),* }
        impl Landmark {
            pub fn photo(&self) -> day::ImageName {
                match self.image_name { $(Photo::$id => res::images::$name),* }
            }
        }
    }
}
photos!(TurtleRock=>turtlerock, SilverSalmonCreek=>silversalmoncreek,
 ChilkootTrail=>chilkoottrail, StMaryLake=>stmarylake, TwinLake=>twinlake,
 LakeMcDonald=>lakemcdonald, CharleyRivers=>charleyrivers, IcyBay=>icybay,
 RainbowLake=>rainbowlake, HiddenLake=>hiddenlake, Chincoteague=>chincoteague, Umbagog=>umbagog);

impl Landmark {
    pub fn banner(&self) -> day::ImageName {
        match self.image_name {
            Photo::TurtleRock => res::images::turtlerock_feature,
            Photo::StMaryLake => res::images::stmarylake_feature,
            Photo::CharleyRivers => res::images::charleyrivers_feature,
            _ => self.photo(),
        }
    }
}

#[derive(Deserialize)]
pub struct Hike {
    pub name: String,
    pub distance: f64,
    pub observations: Vec<Observation>,
}
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Observation {
    pub elevation: [f64; 2],
    pub pace: [f64; 2],
    pub heart_rate: [f64; 2],
}

fn records<T: serde::de::DeserializeOwned>(asset: day::AssetName) -> Vec<T> {
    #[cfg(not(test))]
    let bytes = day::resource(asset).expect("packaged sample data");
    #[cfg(test)]
    let bytes = std::fs::read(std::path::Path::new("resource/assets").join(asset.as_str()))
        .expect("test fixture");
    serde_json::from_slice(bytes.as_slice()).expect("Landmarks JSON schema")
}
pub fn landmarks() -> &'static [Landmark] {
    static DATA: OnceLock<Vec<Landmark>> = OnceLock::new();
    DATA.get_or_init(|| records(res::assets::landmarks_json))
}
pub fn hike() -> &'static Hike {
    static DATA: OnceLock<Vec<Hike>> = OnceLock::new();
    &DATA.get_or_init(|| records(res::assets::hikes_json))[0]
}
#[derive(Clone, Copy, Deserialize, Debug, PartialEq, Eq, Hash)]
pub struct Id(pub u16);
impl Id {
    pub fn place(self) -> &'static Landmark {
        landmarks()
            .iter()
            .find(|l| l.id == self)
            .expect("valid landmark")
    }
}
impl Route for Id {
    fn key(&self) -> String {
        self.0.to_string()
    }
    fn from_key(key: &str) -> Option<Self> {
        let id = Self(key.parse().ok()?);
        landmarks().iter().find(|l| l.id == id).map(|l| l.id)
    }
    fn title(&self) -> String {
        self.place().name.clone()
    }
}

pub fn defaults() -> HashSet<Id> {
    landmarks()
        .iter()
        .filter(|l| l.is_favorite)
        .map(|l| l.id)
        .collect()
}
pub fn filtered(only: bool, favorites: &HashSet<Id>) -> Vec<Id> {
    landmarks()
        .iter()
        .filter(|l| !only || favorites.contains(&l.id))
        .map(|l| l.id)
        .collect()
}
pub fn toggle_id(set: &mut HashSet<Id>, id: Id) {
    if !set.remove(&id) {
        set.insert(id);
    }
}
