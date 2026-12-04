use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize)]
pub struct SafeArgsModel {
    pub service: String,
    pub user: String,
    pub master_key: String    
}

pub type SafeListModel = Vec<String>;

#[derive(Serialize, Deserialize, Clone)]
pub struct SafeModel {
    pub id: String,
    pub leak_count: usize,
    #[serde(default = "default_compute_power")]
    pub compute_power: usize,
    pub notes: String
}

pub fn default_compute_power() -> usize {
    1
}