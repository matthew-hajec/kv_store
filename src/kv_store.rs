use std::collections::HashMap;

pub struct KVStore {
    map: HashMap<String, String>,
}

impl KVStore {
    pub fn get(&self, key: &String) -> Option<&String> {
        
    }

    
    pub fn set(&mut self, key: String, value: String) {
        self.map.insert(key, value);
    }
}

pub fn build() -> KVStore {
    KVStore { HashMap::new() }
}