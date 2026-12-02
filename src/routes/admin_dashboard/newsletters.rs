use actix_web::{
    HttpResponse, ResponseError,
    http::StatusCode,
    web::{self, Json, ReqData},
};
use sqlx::{Executor, PgPool, Postgres, Transaction};
use uuid::Uuid;

use crate::{
    constants::TXT_TECHNICAL_ERROR, domain::common::SuccessResponse, middleware::UserId,
    utils::error_chain_fmt,
};

#[derive(serde::Deserialize, serde::Serialize)]
pub struct NewsletterBody {
    title: String,
    content: String,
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

#[tracing::instrument(name = "Publish a newsletter issue", skip_all)]
pub async fn publish_newsletter(
    body: web::Json<NewsletterBody>,
    db: web::Data<PgPool>,
    user_id: ReqData<UserId>,
) -> Result<HttpResponse, PublishError> {
    let user_id = user_id.into_inner();
    let mut transaction = db
        .begin()
        .await
        .map_err(|e| PublishError::UnexpectedError(anyhow::anyhow!(e)))?;

    let issue_id = insert_newsletter_issue(&mut transaction, &body.title, &body.content, user_id)
        .await
        .map_err(|e| PublishError::UnexpectedError(anyhow::anyhow!(e)))?;

    enqueue_delivery_tasks(&mut transaction, issue_id)
        .await
        .map_err(|e| PublishError::UnexpectedError(anyhow::anyhow!(e)))?;

    transaction
        .commit()
        .await
        .map_err(|e| PublishError::UnexpectedError(anyhow::anyhow!(e)))?;

    let response = HttpResponse::build(StatusCode::OK).json(Json(SuccessResponse {
        success: true,
        message: "Newsletter published".to_owned(),
        data: None,
    }));

    Ok(response)
}

#[tracing::instrument(skip_all)]
async fn insert_newsletter_issue(
    transaction: &mut Transaction<'_, Postgres>,
    title: &str,
    content: &str,
    user_id: UserId,
) -> Result<Uuid, sqlx::Error> {
    let newsletter_issue_id = Uuid::new_v4();
    let query = sqlx::query!(
        r#"
            INSERT INTO newsletter_issues(
                newsletter_issue_id,
                title,
                content,
                published_at,
                user_id
            )
            VALUES ($1, $2, $3, now(), $4)
        "#,
        newsletter_issue_id,
        title,
        content,
        *user_id,
    );

    transaction.execute(query).await?;

    Ok(newsletter_issue_id)
}

#[tracing::instrument(skip_all)]
async fn enqueue_delivery_tasks(
    transaction: &mut Transaction<'_, Postgres>,
    newsletter_issue_id: Uuid,
) -> Result<(), sqlx::Error> {
    let query = sqlx::query!(
        r#"
            INSERT INTO issue_delivery_queue(
                newsletter_issue_id,
                subscriber_email
            )
            SELECT $1, email
            FROM subscriptions
            WHERE status = 'confirmed'
        "#,
        newsletter_issue_id,
    );

    transaction.execute(query).await?;

    Ok(())
}
