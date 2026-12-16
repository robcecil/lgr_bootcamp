use std::collections::HashMap;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize,PartialEq)]
pub enum Status {
    Open,
    InProgress,
    Resolved,
    Closed
}
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Epic {
    pub name: String,
    pub description: String,
    pub status: Status,
    pub stories: Vec<u32>
}

impl Epic {
    pub fn new(name: String, description: String) -> Self {
        Epic {
            name,
            description,
            status: Status::Open,
            stories: vec![]
        }
        //todo!() // by default the status should be set to open and the stories should be an empty vector
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Story {
    pub name: String,
    pub description: String,
    pub status: Status
}

impl Story {
    pub fn new(name: String, description: String) -> Self {
        Story {
            name,
            description,
            status: Status::Open,
        }
        //todo!() // by default the status should be set to open
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct DBState {
    pub last_item_id: u32,
    // The JSON’s object keys are strings, so the map keys use String; the IDs inside stories are JSON numbers, so those use u64
    pub epics: HashMap<String, Epic>,
    pub stories: HashMap<String, Story>,
    // This struct represents the entire db state which includes the last_item_id, epics, and stories
    // TODO: add fields (make sure the fields are public)
}