use axum::{extract::FromRequestParts, http::header};

use crate::{app::{AppState}, error::AppError};

const ADMIN_SECRET_KEY: &str = "im-the-admin";

pub struct Admin;

impl FromRequestParts<AppState> for Admin{
    type Rejection = AppError;

    async fn from_request_parts(
        parts: &mut axum::http::request::Parts,
        _state: &AppState,
    ) -> Result<Self, Self::Rejection> 
    {
        let Some(auth) = parts.headers.get(header::AUTHORIZATION) else
        { 
            return Err(AppError::MissingAuthorize);
        };

        if auth == ADMIN_SECRET_KEY {
            Ok(Admin)
        } else {
            Err(AppError::InvalidCredentials)
        }
    }    
}