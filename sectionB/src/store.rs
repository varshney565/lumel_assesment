use std::{
    sync::{Arc,Mutex},
    collections::HashMap,
    time::SystemTime,
};

#[derive(Clone)]
pub struct Reservation {
    pub user_id:String,
    pub expires_at: SystemTime,
}

#[derive(Default)]
pub struct Store {
    pub inventory: i64,
    pub reservations: HashMap<String,Reservation>,
    pub waitlist: Vec<String>,
}

pub type ShareStore = Arc<Mutex<Store>>;