use sqlx::{Executor, PgPool, Postgres, Transaction};
use uuid::Uuid;

use crate::{middleware::UserId, routes::admin_dashboard::newsletters::PublishedNewsletter};

#[tracing::instrument(skip_all)]
pub async fn insert_newsletter_issue(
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
pub async fn enqueue_delivery_tasks(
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

#[tracing::instrument(skip_all)]
pub async fn published_newsletters(db: &PgPool) -> Result<Vec<PublishedNewsletter>, sqlx::Error> {
    let list = sqlx::query_as(
        r#"
            SELECT ni.title, ni.content, ni.published_at, ni.sent_at, u.username AS admin_username
            FROM newsletter_issues AS ni
            JOIN users as u ON u.user_id = ni.user_id
        "#,
    )
    .fetch_all(db)
    .await?;

    Ok(list)
}
