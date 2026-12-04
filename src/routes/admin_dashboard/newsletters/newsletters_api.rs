use actix_web::{
    HttpResponse,
    http::StatusCode,
    web::{self, Json, ReqData},
};
use sqlx::PgPool;

use super::newsletters_db::*;
use super::*;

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

#[tracing::instrument(name = "Get published newsletters", skip_all)]
pub async fn get_published_newsletters(
    db: web::Data<PgPool>,
) -> Result<Json<PublishedNewslettersResponse>, PublishError> {
    let published_newsletters = published_newsletters(&db)
        .await
        .map_err(|e| PublishError::UnexpectedError(anyhow::anyhow!(e)))?;

    Ok(Json(PublishedNewslettersResponse {
        newsletters: published_newsletters,
    }))
}
