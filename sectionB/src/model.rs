use serde::{Deserialize, Serialize};

#[derive(Serialize,Deserialize)]
pub struct InitBody {
    pub count: i64,
}

#[derive(Serialize,Deserialize)]
pub struct ReserveBody {
    pub user_id:String,
}