use std::collections::HashMap;

pub enum Status {
    Open,
    InProgress,
    Resolved,
    Closed
}

pub struct Epic {
    pub name: String,
    pub description: String,
    pub status: Status,
    pub stories: Vec<u64>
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

pub struct DBState {
    pub last_item_id: i32,
    pub epics: HashMap<String, Epic>,
    pub stories: HashMap<String, Story>,
    // This struct represents the entire db state which includes the last_item_id, epics, and stories
    // TODO: add fields (make sure the fields are public)
}