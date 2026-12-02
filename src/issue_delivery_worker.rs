use std::time::Duration;

use sqlx::{Executor, PgPool, PgTransaction, Row};
use tracing::{Span, field::display};
use uuid::Uuid;

use crate::{
    configuration::{Configuration, EmailClientConfiguration},
    domain::subscriber::ValidEmail,
    email_client::EmailClient,
    startup::get_connection_pool,
};

struct NewsletterIssue {
    title: String,
    content: String,
}

pub async fn run_worker_until_stopped(configuration: Configuration) -> Result<(), anyhow::Error> {
    let db = get_connection_pool(&configuration.database);

    let sender_email = configuration
        .email_client
        .sender()
        .expect("Invalid sender email address.");

    let timeout = configuration.email_client.timeout();
    let EmailClientConfiguration {
        base_url,
        sandbox_base_url,
        sender_email: _,
        authorization_token,
        timeout_milliseconds: _,
        sandbox_id,
    } = configuration.email_client;

    let email_client = EmailClient::new(
        base_url,
        sender_email,
        "Tyrell Corporation Worker".to_owned(),
        authorization_token,
        timeout,
        sandbox_id,
        sandbox_base_url,
    );

    worker_loop(db, email_client).await
}

async fn worker_loop(db: PgPool, email_client: EmailClient) -> Result<(), anyhow::Error> {
    loop {
        match try_execute_task(&db, &email_client).await {
            Ok(ExecutionOutcome::EmptyQueue) => {
                tokio::time::sleep(Duration::from_secs(10)).await;
            }
            Err(_) => {
                tokio::time::sleep(Duration::from_secs(1)).await;
            }
            Ok(ExecutionOutcome::TaskCompleted) => (),
        }
    }
}

#[tracing::instrument(skip_all)]
async fn get_issue(db: &PgPool, issue_id: Uuid) -> Result<Option<NewsletterIssue>, anyhow::Error> {
    let issue = sqlx::query_as!(
        NewsletterIssue,
        r#"
            SELECT title, content
            FROM newsletter_issues
            WHERE
                newsletter_issue_id = $1
                AND
                sent_at IS NULL
        "#,
        issue_id
    )
    .fetch_optional(db)
    .await?;

    Ok(issue)
}

enum ExecutionOutcome {
    TaskCompleted,
    EmptyQueue,
}

#[tracing::instrument(
    skip_all,
    fields(
        newsletter_issue_id=tracing::field::Empty,
        subscriber_email=tracing::field::Empty
    ),
    err
)]
async fn try_execute_task(
    db: &PgPool,
    email_client: &EmailClient,
) -> Result<ExecutionOutcome, anyhow::Error> {
    let task = dequeue_task(db).await?;
    if task.is_none() {
        return Ok(ExecutionOutcome::EmptyQueue);
    }
    let (mut transaction, issue_id, email) = task.unwrap();

    Span::current()
        .record("newsletter_issue_id", display(issue_id))
        .record("subscriber_email", display(&email));

    match ValidEmail::parse(email.clone()) {
        Ok(email) => {
            let issue = get_issue(db, issue_id).await?;
            let Some(issue) = issue else {
                return Err(anyhow::anyhow!(
                    "Issue exists in queue but had been sent before."
                ));
            };
            if let Err(err) = email_client
                .send_email(&email, &issue.title, &issue.content)
                .await
            {
                tracing::error!(
                    error.cause_chain = ?err,
                    error.message = %err,
                    "Failed to deliver issue to a confirmed subscriber. Skipping this issue.",
                );
            } else {
                let query = sqlx::query!(
                    r#"
                        UPDATE newsletter_issues
                        SET sent_at = now()
                        WHERE newsletter_issue_id = $1
                    "#,
                    issue_id
                );

                transaction.execute(query).await?;
            }
        }
        Err(err) => {
            tracing::error!(
                error.cause_chain = ?err,
                error.message = %err,
                "Skipping a confirmed subscriber. Their stored contact details are invalid",
            );
        }
    }

    delete_task(transaction, issue_id, &email).await?;

    Ok(ExecutionOutcome::TaskCompleted)
}

#[tracing::instrument(skip_all)]
async fn dequeue_task(
    db: &PgPool,
) -> Result<Option<(PgTransaction<'_>, Uuid, String)>, anyhow::Error> {
    let mut transaction = db.begin().await?;
    let query = sqlx::query!(
        r#"
            SELECT newsletter_issue_id, subscriber_email
            FROM issue_delivery_queue
            FOR UPDATE
            SKIP LOCKED
            LIMIT 1
        "#,
    );

    let maybe_issue = transaction.fetch_optional(query).await?;

    if let Some(issue_row) = maybe_issue {
        let newsletter_issue_id = issue_row.try_get("newsletter_issue_id")?;
        let subscriber_email = issue_row.try_get("subscriber_email")?;
        Ok(Some((transaction, newsletter_issue_id, subscriber_email)))
    } else {
        Ok(None)
    }
}

#[tracing::instrument(skip_all)]
async fn delete_task(
    mut transaction: PgTransaction<'_>,
    issue_id: Uuid,
    email: &str,
) -> Result<(), anyhow::Error> {
    let query = sqlx::query!(
        r#"
            DELETE FROM issue_delivery_queue
            WHERE
            newsletter_issue_id = $1 AND
            subscriber_email = $2
        "#,
        issue_id,
        email
    );

    transaction.execute(query).await?;
    transaction.commit().await?;
    Ok(())
}
