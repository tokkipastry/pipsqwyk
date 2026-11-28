use crate::user::{User, UserAuth};
use crate::{config::Config, user};
use sea_orm::{
    ActiveModelTrait, ConnectOptions, ConnectionTrait, Database as SeaDatabase, DatabaseConnection,
    DbErr, EntityTrait, Set, Statement,
};

#[derive(Clone)]
pub struct Database(DatabaseConnection);

impl Database {
    pub async fn new(config: &Config) -> Result<Self, DbErr> {
        let co = ConnectOptions::new(config.database());

        let c = SeaDatabase::connect(co).await?;
        let db = Self(c);

        db.ensure_default_users(config).await;
        Ok(db)
    }

    async fn ensure_default_users(&self, config: &Config) {
        // let null = User::null();
        // let root = User::root();

        self.0
            .execute_raw(Statement::from_string(
                sea_orm::DatabaseBackend::Sqlite,
                "CREATE TABLE IF NOT EXISTS user (id INTEGER PRIMARY KEY, auth TEXT)",
            ))
            .await
            .unwrap();

        let null_exists = self.get_user(0).await.is_some();
        let root_exists = self.get_user(0).await.is_some();

        if !null_exists {
            let null = User::null();
            self.add_user(null).await.expect("TODO: panic message");
        }

        if !root_exists {
            let mut root = User::root();
            root.new_password(config.root_password());
            self.add_user(root).await.expect("TODO: panic message");
        }
    }

    pub async fn add_user(&self, user: User) -> Result<User, DbErr> {
        let user = crate::user::ActiveModel {
            id: Set(user.get_id()),
            auth: Set(user.get_auth().map(|a| a.to_string())),
        };

        user.insert(&self.0).await.map(|u| User::from(u))
    }

    pub async fn delete_user_by_id(&self, id: u32) -> Result<(), DbErr> {
        let user = if let Some(u) = self.get_user(id).await {
            u
        } else {
            return Err(DbErr::Custom("user id does not exist".to_owned()))
        };

        let model = crate::user::ActiveModel {
            id: Set(user.get_id()),
            auth: Set(user.get_auth().map(|a| a.to_string())),
        };

        model.delete(&self.0).await.unwrap();

        Ok(())
    }

    /// I think this might work,, unable to test currently
    /// TODO: test this
    pub async fn change_user(&self, new_user: User) -> Result<User, DbErr> {
        let id = new_user.get_id();
        self.delete_user_by_id(id).await?;
        self.add_user(new_user).await
    }

    pub async fn get_user(&self, user_id: u32) -> Option<User> {
        let user: Option<crate::user::Model> = crate::user::Entity::find_by_id(user_id)
            .one(&self.0)
            .await
            .ok()?;
        user.map(|u| User::from(u))
    }
}
