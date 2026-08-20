use std::convert::Infallible;

use axum::extract::FromRequestParts;
use sqlx::MySqlPool;

use crate::app::AppState;
use crate::models::{Asset, UserRecord};

pub struct Repository {
    pub db: MySqlPool,
}

impl Repository {

    pub async fn list_assets(&self) -> sqlx::Result<Vec<Asset>> {
        sqlx::query_as!(
            Asset,
            "SELECT CAST(id AS SIGNED) AS id, name, unit_value FROM assets;"
        )
        .fetch_all(&self.db)
        .await
    }

    pub async fn create_asset(&self, name: String, unit_value: f64) -> sqlx::Result<Asset> {

        let result = sqlx::query!(
            "INSERT INTO assets (name, unit_value) VALUES (?, ?)",
            name,
            unit_value
        )
        .execute(&self.db)
        .await?;

        // 2. Recupera o ID gerado pelo AUTO_INCREMENT
        let id = result.last_insert_id() as i64;

        // 3. Busca o registro recém-criado para retornar
        sqlx::query_as!(
            Asset,
            "SELECT CAST(id AS SIGNED) AS id, name, unit_value FROM assets WHERE id = ?",
            id
        )
        .fetch_one(&self.db)
        .await
    }

pub async fn update_asset(
    &self,
    asset_id: i64,
    name: Option<String>,
    unit_value: Option<f64>,
) -> sqlx::Result<Option<Asset>> {
    // 1. Executa a atualização usando '?' e COALESCE
    let result = sqlx::query!(
        "UPDATE assets
         SET name = COALESCE(?, name),
             unit_value = COALESCE(?, unit_value)
         WHERE id = ?",
        name,
        unit_value,
        asset_id
    )
    .execute(&self.db)
    .await?;

    // 2. Se nenhuma linha foi afetada/encontrada, retorna None
    if result.rows_affected() == 0 {
        return Ok(None);
    }

    // 3. Busca o registro atualizado
    sqlx::query_as!(
        Asset,
        "SELECT CAST(id AS SIGNED) AS id, name, unit_value FROM assets WHERE id = ?",
        asset_id
    )
    .fetch_optional(&self.db)
    .await
}

pub async fn add_user(&self, username: &str, password_hash: &str) -> sqlx::Result<UserRecord> {
        let result = sqlx::query!(
            "INSERT INTO users (username, password_hash) VALUES (?, ?)",
            username,
            password_hash,
        )
        .execute(&self.db)
        .await?;

        let id = result.last_insert_id() as i64;

        sqlx::query_as!(
            UserRecord,
            "SELECT CAST(id AS SIGNED) AS id, username, password_hash FROM users WHERE id = ?",
            id
        )
        .fetch_one(&self.db)
        .await
    }

    pub async fn get_user_by_name(&self, username: &str) -> sqlx::Result<Option<UserRecord>> {
    sqlx::query_as!(
        UserRecord,
        "SELECT CAST(id AS SIGNED) AS id, username, password_hash
            FROM users
            WHERE username = ?;",
        username
    )
    .fetch_optional(&self.db)
    .await
    }
    
}

impl FromRequestParts<AppState> for Repository {
    type Rejection = Infallible;

    async fn from_request_parts(
        _parts: &mut axum::http::request:: Parts,
        state: &AppState,
    ) -> Result<Self, Self::Rejection> {
        Ok(Self {
            db: state.db.clone(),
        })
    }
}

#[cfg(test)]
impl From<sqlx::MySqlPool> for Repository {
    fn from(db: sqlx::MySqlPool) -> Self {
        Self { db }
    }
}