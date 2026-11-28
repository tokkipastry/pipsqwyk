use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize, Clone)]
pub enum WebsocketMessage {
    Login {
        id: u32,
        password: String,
    },
    ChangePassword {
        id: u32,
        password: String,
        new_password: String,
    },
    DeleteUser {
        id: u32,
        password: String,
    },
    SendMessage(super::message::Message),
}
