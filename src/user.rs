use std::fmt::{Display, Formatter};
use std::num::ParseIntError;
use std::str::FromStr;
use argon2::{PasswordHasher, PasswordHash, PasswordVerifier};
use argon2::password_hash::phc;

/// # User
/// structure containing a user's ID and authentication data.
///
/// # Notes
///
/// - `auth.is_none()` is a federated/external user.
/// - PartialEq/Eq ignores auth.
#[derive(Debug)]
pub struct User {
    id: u32,
    auth: Option<UserAuth>,
}

impl User {

    /// Creates a new instance of `User` `auth` is optional.
    pub fn new(id: impl Into<Self>, auth: Option<UserAuth>) -> Self {
        let mut user = id.into();

        // Tries to merge any existence of `UserAuth` provided.
        if user.auth.is_none() {
            user.auth = auth;
        }

        user
    }

    pub const fn null() -> Self {
        Self {
            id: 0,
            auth: None,
        }
    }

    pub const fn root() -> Self {
        Self {
            id: 1,
            auth: None,
        }
    }

    pub fn get_id(&self) -> u32 {
        self.id
    }

    pub fn is_local(&self) -> bool {
        self.auth.is_some()
    }

    pub fn is_external(&self) -> bool {
        !self.is_local()
    }

    pub fn get_auth(&self) -> Option<&UserAuth> {
        self.auth.as_ref()
    }

    pub fn new_password(&mut self, password: &str) {
        self.auth = Some(UserAuth::new(password));
    }

    pub fn change_auth(&mut self, new_auth: UserAuth) {
        self.auth = Some(new_auth);
    }

    pub fn verify(&self, password: &str) -> bool {
        if let Some(auth) = &self.auth && auth.verify(password) {
            true
        } else {
            false
        }
    }
}

impl Default for User {
    fn default() -> Self {
        Self::null()
    }
}

impl Display for User {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        write!(f, "{:X}", self.id)
    }
}

impl FromStr for User {
    type Err = ParseIntError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        u32::from_str_radix(s, 16).map(|n| n.into())
    }
}

impl From<u32> for User {
    fn from(id: u32) -> Self {
        Self {
            id, auth: None
        }
    }
}

impl PartialEq for User {
    fn eq(&self, other: &Self) -> bool {
        self.id == other.id
    }
}

impl From<db::Model> for User {
    fn from(model: db::Model) -> Self {
        Self {
            id: model.id,
            auth: model.auth.map(|s| s.parse().ok()).flatten(),
        }
    }
}

#[test]
fn user_print() {
    let u = User {
        id: 0x12345678,
        auth: None,
    };

    assert_eq!(u.to_string(), "12345678");
}

#[test]
fn user_parse() {
    let u = "12345678";
    let user = User { id: 0x12345678, auth: None };
    assert_eq!(user, u.parse().unwrap());
}

#[derive(Debug)]
pub struct UserAuth(PasswordHash);

impl UserAuth {
    pub fn new(password: &str) -> Self {
        let hasher = argon2::Argon2::default();
        let hash = hasher.hash_password(password.as_bytes()).unwrap();
        Self(hash)
    }

    pub fn verify(&self, password: &str) -> bool {
        let hasher = argon2::Argon2::default();
        hasher.verify_password(password.as_bytes(), &self.0).is_ok()
    }
}

impl Display for UserAuth {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0.to_string())
    }
}

impl FromStr for UserAuth {
    type Err = phc::Error;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Ok(UserAuth(s.parse()?))
    }
}

pub mod db {
    use sea_orm::entity::prelude::*;
    use crate::user::User;

    #[sea_orm::model]
    #[derive(Clone, Debug, PartialEq, Eq, DeriveEntityModel)]
    #[sea_orm(table_name = "user")]
    pub struct Model {
        #[sea_orm(primary_key)]
        pub id: u32,
        pub auth: Option<String>,
    }

    impl ActiveModelBehavior for ActiveModel {}
    impl From<super::User> for Model {
        fn from(value: User) -> Self {
            Self {
                id: value.id,
                auth: value.auth.map(|a| a.to_string()),
            }
        }
    }
}
