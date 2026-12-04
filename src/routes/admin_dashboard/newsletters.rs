use actix_web::{HttpResponse, ResponseError, http::StatusCode};
use chrono::Utc;
use serde::Serialize;
use sqlx::prelude::FromRow;

use crate::{
    constants::TXT_TECHNICAL_ERROR, domain::common::SuccessResponse, middleware::UserId,
    utils::error_chain_fmt,
};

#[derive(serde::Deserialize, serde::Serialize)]
pub struct NewsletterBody {
    title: String,
    content: String,
}

#[derive(FromRow, Serialize)]
struct PublishedNewsletter {
    title: String,
    content: String,
    published_at: chrono::DateTime<Utc>,
    sent_at: Option<chrono::DateTime<Utc>>,
    admin_username: String,
}

#[derive(Serialize)]
pub struct PublishedNewslettersResponse {
    newsletters: Vec<PublishedNewsletter>,
}

#[derive(thiserror::Error)]
pub enum PublishError {
    #[error("Authentication failed")]
    AuthError(#[source] anyhow::Error),
    #[error(transparent)]
    UnexpectedError(#[from] anyhow::Error),
}
impl std::fmt::Debug for PublishError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        error_chain_fmt(self, f)
    }
}
impl ResponseError for PublishError {
    fn status_code(&self) -> StatusCode {
        match self {
            PublishError::UnexpectedError(_) => StatusCode::INTERNAL_SERVER_ERROR,
            PublishError::AuthError(_) => StatusCode::UNAUTHORIZED,
        }
    }
    fn error_response(&self) -> HttpResponse<actix_web::body::BoxBody> {
        let res_err = SuccessResponse {
            success: false,
            message: TXT_TECHNICAL_ERROR.to_owned(),
            data: None,
        };

        let mut response = HttpResponse::build(self.status_code());

        match self {
            PublishError::UnexpectedError(_) => response.json(res_err),
            PublishError::AuthError(e) => response.json(SuccessResponse {
                message: e.to_string(),
                ..res_err
            }),
        }
    }
}

mod newsletters_api;
mod newsletters_db;
pub use newsletters_api::{get_published_newsletters, publish_newsletter};
