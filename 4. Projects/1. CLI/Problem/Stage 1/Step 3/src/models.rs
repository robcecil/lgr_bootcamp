use serde::{Serialize, Deserialize};
use std::collections::HashMap;

#[derive(Debug, Clone, Serialize, Deserialize,PartialEq, Eq)]
pub enum Status {
    Open,
    InProgress,
    Resolved,
    Closed
}

#[derive(Debug, Clone, Serialize, Deserialize,PartialEq, Eq)]
pub struct Epic {
    pub name: String,
    pub description: String,
    pub status: Status,
    pub stories: Vec<u32>,
}

impl Epic {
    pub fn new(name: String, description: String) -> Self {
        Self {
            name,
            description,
            status: Status::Open,
            stories: vec![]
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize,PartialEq, Eq)]
pub struct Story {
    pub name: String,
    pub description: String,
    pub status: Status,
}

impl Story {
    pub fn new(name: String, description: String) -> Self {
        Self {
            name,
            description,
            status: Status::Open,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize,PartialEq, Eq)]
pub struct DBState {
    pub last_item_id: u32,
    // The DB JSON’s object keys are strings, so the map keys use String; the IDs inside stories are JSON numbers, so those use u64
    pub epics: HashMap<u32, Epic>,
    pub stories: HashMap<u32, Story>
    
}

impl DBState {
    pub fn get_new_id(&mut self) -> u32 {
        println!("get_new_id");
        let new_id = dbg!(self.last_item_id + 1);
        self.last_item_id = new_id;
        new_id
    }
}