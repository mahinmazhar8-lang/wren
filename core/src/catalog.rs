//! The list of models the app can download. A newer list can be fetched, so a
//! new generation of models reaches people without a new app release.
use serde::{Deserialize, Serialize};

/// Raise when a model needs engine features that older app builds don't have.
pub const ENGINE: u32 = 1;

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct ChatParams {
    /// How this family of models marks who is speaking.
    pub open: String,
    pub close: String,
    pub assistant: String,
    /// Text placed at the start of every answer, for models that would otherwise think out loud.
    #[serde(default)]
    pub prefill: String,
    pub temp: f32,
    pub top_p: f32,
    pub top_k: i32,
    pub presence: f32,
    pub ctx: i32,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct ImageParams {
    pub steps: i32,
    pub cfg: f32,
    pub method: String,
    pub scheduler: String,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Model {
    pub id: String,
    pub name: String,
    pub about: String,
    pub repo: String,
    pub file: String,
    pub size: u64,
    /// Memory in GB (as the system reports it) below which this model is not offered.
    pub min_ram: u64,
    pub engine: u32,
    pub licence: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub chat: Option<ChatParams>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub image: Option<ImageParams>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct LibrarySource {
    pub id: String,
    pub name: String,
    pub about: String,
    pub repo: String,
    pub prefix: String,
    pub suffix: String,
    pub size: u64,
    pub licence: String,
    /// How many pieces, oldest and most essential articles first, come with the upgrade.
    pub core: usize,
    pub core_size: u64,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Catalog {
    /// Small chat model that ships inside the app.
    pub starter: Model,
    pub chat: Vec<Model>,
    pub image: Vec<Model>,
    pub library: LibrarySource,
}

impl Catalog {
    pub fn parse(s: &str) -> Option<Catalog> {
        let mut c: Catalog = serde_json::from_str(s).ok()?;
        c.chat.retain(|m| m.engine <= ENGINE && m.chat.is_some());
        c.image.retain(|m| m.engine <= ENGINE && m.image.is_some());
        (!c.chat.is_empty() && !c.image.is_empty() && c.starter.chat.is_some()).then_some(c)
    }
    pub fn bundled() -> Catalog {
        Self::parse(include_str!("../catalog.json")).expect("bundled catalog")
    }
    pub fn all(&self) -> impl Iterator<Item = &Model> {
        self.chat.iter().chain(&self.image)
    }
    /// Everything the one-tap upgrade downloads.
    pub fn upgrade_size(&self) -> u64 {
        self.chat[0].size + self.image[0].size + self.library.core_size
    }
    pub fn get(&self, id: &str) -> Option<&Model> {
        self.all().find(|m| m.id == id)
    }
}

impl ChatParams {
    pub fn turn(&self, role: &str, text: &str) -> String {
        let role = if role == "assistant" { &self.assistant } else { role };
        format!("{}{role}\n{text}{}", self.open, self.close)
    }
    pub fn answer_start(&self) -> String {
        format!("{}{}\n{}", self.open, self.assistant, self.prefill)
    }
}

impl Model {
    pub fn kind(&self) -> &'static str {
        if self.chat.is_some() { "chat" } else { "image" }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn ignores_models_this_build_cannot_run() {
        let mut v: serde_json::Value = serde_json::from_str(include_str!("../catalog.json")).unwrap();
        let mut future = v["chat"][0].clone();
        future["id"] = "future".into();
        future["engine"] = 99.into();
        v["chat"].as_array_mut().unwrap().insert(0, future);
        let c = Catalog::parse(&v.to_string()).unwrap();
        assert!(c.get("future").is_none());
        assert!(c.get("light").is_some());
        assert!(Catalog::parse("{}").is_none());
    }
    #[test]
    fn the_upgrade_stays_under_one_and_a_half_gigabytes() {
        assert!(Catalog::bundled().upgrade_size() < 1_500_000_000);
    }
}
