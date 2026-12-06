use fake::{
    Fake,
    faker::{internet::en::SafeEmail, name::en::Name},
};
use linkify::{LinkFinder, LinkKind};
use uuid::Uuid;
use wiremock::{
    Mock, MockBuilder, ResponseTemplate,
    matchers::{self, method},
};
use zero2prod::{domain::common::SuccessResponse, email_client::EmailSuccessResponse};

use crate::helpers::{TestApp, spawn_app, wait_secs};

fn when_sending_an_email() -> MockBuilder {
    Mock::given(matchers::header_exists("Api-Token")).and(method("POST"))
}

async fn create_unconfirmed_subscriber(test_app: &TestApp) -> reqwest::Response {
    // Create an unconfirmed (default) subscriber
    let name: String = Name().fake();
    let email: String = SafeEmail().fake();
    let body = serde_json::json!({
        "name": name,
        "email": email,
    });

    // We're unwrapping here because we don't test this functionality here.
    // Posting subscriptions and email sending should be working at this point.
    let response = test_app
        .post_subscriptions(&body.to_string())
        .await
        .error_for_status()
        .unwrap();

    response
}

async fn create_confirmed_subscriber(test_app: &TestApp) -> reqwest::Response {
    // The response value is the response from email testing API
    // in the format: {success: bool, message_ids: [message_id]}
    // We then send another request to email testing api with the message_id
    // for the contents of the email in the inbox.
    let response = create_unconfirmed_subscriber(&test_app).await;
    let json: SuccessResponse = response.json().await.unwrap();
    let data: EmailSuccessResponse = serde_json::from_value(json.data.unwrap()).unwrap();
    let message_id = data.message_ids[0].clone();

    let email_txt = test_app
        .email_client
        .get_sent_message_txt(message_id)
        .await
        .unwrap()
        .text()
        .await
        .unwrap();

    let mut link_finder = LinkFinder::new();
    link_finder.kinds(&[LinkKind::Url]);

    let maybe_link = link_finder.links(&email_txt).last();
    if let Some(link) = maybe_link
        && link.as_str().contains("/confirm?")
    {
        reqwest::Client::new()
            .get(link.as_str())
            .send()
            .await
            .expect("Failed To execute request.")
    } else {
        panic!("Email confirm link was malformed!");
    }
}

#[tokio::test]
async fn it_doesnt_deliver_newsletters_to_unconfirmed_subscribers() {
    wait_secs(5).await;
    let test_app = spawn_app().await;

    test_app.test_user.login(&test_app).await;

    let response = create_unconfirmed_subscriber(&test_app).await;
    assert_eq!(response.status().as_u16(), 200);

    let newsletter_body = serde_json::json!({
        "title": "Test Newsletter Title",
        "content": "Newsletter body.",
    });

    let response = test_app.post_newsletters(newsletter_body, None).await;

    // The request should return 200 as it will silently avoid sending
    // newsletters to unconfirmed subscribers.
    // To test correctly, check email inbox to see if
    // any emails are sent to the unconfirmed subscriber created above
    assert_eq!(response.status().as_u16(), 200);

    test_app.dispatch_all_pending_emails().await;
}

#[tokio::test]
async fn it_delivers_newsletters_to_confirmed_subscribers() {
    wait_secs(5).await;
    let test_app = spawn_app().await;
    test_app.test_user.login(&test_app).await;

    let response = create_confirmed_subscriber(&test_app).await;
    assert_eq!(response.status().as_u16(), 200);

    let newsletter_body = serde_json::json!({
        "title": "Test Newsletter Title",
        "content": "Newsletter body.",
    });

    let response = test_app.post_newsletters(newsletter_body, None).await;

    assert_eq!(response.status().as_u16(), 200);

    test_app.dispatch_all_pending_emails().await;
}

#[tokio::test]
async fn it_returns_400_for_invalid_newsletter_data() {
    wait_secs(5).await;
    let test_app = spawn_app().await;
    test_app.test_user.login(&test_app).await;

    let test_cases = vec![
        (
            serde_json::json!({
                "content": "Newsletter body as plain text",
            }),
            "missing title",
        ),
        (
            serde_json::json!({"title": "Newsletter!"}),
            "missing content",
        ),
    ];

    for (invalid_body, error_message) in test_cases {
        let response = test_app.post_newsletters(invalid_body, None).await;

        assert_eq!(
            response.status().as_u16(),
            400,
            "The API did not return 400 Bad Request when the payload was {}.",
            error_message
        )
    }
}

#[tokio::test]
async fn it_idempotently_handles_newsletter_creation() {
    wait_secs(5).await;
    let test_app = spawn_app().await;
    test_app.test_user.login(&test_app).await;

    let response = create_confirmed_subscriber(&test_app).await;
    assert_eq!(response.status().as_u16(), 200);

    let newsletter_body = serde_json::json!({
        "title": "Newsletter Title Idempotent",
        "content": "Newsletter content as plain text idempotent",
        "idempotency_key": &uuid::Uuid::new_v4().to_string()
    });

    let response = test_app
        .post_newsletters(newsletter_body.clone(), None)
        .await;
    assert_eq!(response.status().as_u16(), 200);

    let response = test_app
        .post_newsletters(newsletter_body.clone(), None)
        .await;
    assert_eq!(response.status().as_u16(), 200);

    test_app.dispatch_all_pending_emails().await;
}

#[tokio::test]
async fn it_handles_concurrent_form_submissions_gracefully() {
    wait_secs(5).await;
    let test_app = spawn_app().await;
    create_confirmed_subscriber(&test_app).await;
    test_app.test_user.login(&test_app).await;

    let newsletter_request_body = serde_json::json!({
        "title": "Newsletter Title Graceful",
        "content": "Newsletter body as plain text graceful.",
    });

    let idem_key = Uuid::new_v4().to_string();
    let response1 =
        test_app.post_newsletters(newsletter_request_body.clone(), Some(idem_key.clone()));
    let response2 = test_app.post_newsletters(newsletter_request_body, Some(idem_key));

    let (response1, response2) = tokio::join!(response1, response2);

    test_app.dispatch_all_pending_emails().await;

    assert_eq!(response1.status(), response2.status());
    assert_eq!(
        response1.text().await.unwrap(),
        response2.text().await.unwrap()
    );
}

//#[tokio::test]
async fn it_on_error_does_not_send_duplicate_newsletter_deliveries() {
    let test_app = spawn_app().await;

    let newsletter_body = serde_json::json!({
        "title": "Newsletter Mock Title",
        "content": "Newsletter Mock Body",
    });

    create_confirmed_subscriber(&test_app).await;
    create_confirmed_subscriber(&test_app).await;

    test_app.test_user.login(&test_app).await;

    when_sending_an_email()
        .respond_with(ResponseTemplate::new(200))
        .up_to_n_times(1)
        .expect(1)
        .mount(&test_app.email_server)
        .await;
    when_sending_an_email()
        .respond_with(ResponseTemplate::new(500))
        .up_to_n_times(1)
        .expect(1)
        .mount(&test_app.email_server)
        .await;

    let response = test_app
        .post_newsletters(newsletter_body.clone(), None)
        .await;
    assert_eq!(response.status().as_u16(), 500);

    when_sending_an_email()
        .respond_with(ResponseTemplate::new(200))
        .expect(1)
        .named("Delivery retry")
        .mount(&test_app.email_server)
        .await;

    let response = test_app.post_newsletters(newsletter_body, None).await;
    assert_eq!(response.status().as_u16(), 200);
}
