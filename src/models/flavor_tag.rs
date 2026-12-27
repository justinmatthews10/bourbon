use laravel::model::model;
use laravel::prelude::*;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum FlavorFamily {
    Sweet,
    Fruit,
    Spice,
    Wood,
    Grain,
    Other,
}

/// One of a fixed list, from `data/seed/flavor-tags.csv`. Ordered by id they are in that file's order, family by family.
#[model]
pub struct FlavorTag {
    pub id: u64,
    pub name: String,
    pub family: FlavorFamily,
}
