use serde::{Deserialize, Serialize};

// use sea_orm::entity::prelude::*;
//
#[derive(Deserialize, Serialize, Debug, Clone)]
pub struct Message {
    pub receiving_user: u32,
    pub receiving_server: String,
    pub sending_user: u32,
    pub sending_server: String,
    pub content: String,
}
//
// #[sea_orm::model]
// #[derive(Clone, Debug, PartialEq, DeriveEntityModel)]
// #[sea_orm(table_name = "message")]
// struct Model {
//     #[sea_orm(primary_key)]
//     id: u64,
//     sending_user: u32,
//     sending_server: String,
//     content: String,
// }
//
// impl ActiveModelBehavior for ActiveModel {}
//
// impl From<Message> for Model {
//     fn from(message: Message) -> Self {
//
//     }
// }
