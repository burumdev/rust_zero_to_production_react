use zero2prod::issue_delivery_worker::run_worker_until_stopped;
use zero2prod::telemetry::{get_subscriber, init_subscriber};
use zero2prod::{configuration::get_configuration, startup::Application};

#[tokio::main]
async fn main() -> Result<(), anyhow::Error> {
    let subscriber = get_subscriber("zero2prod".into(), "info".into(), std::io::stdout);
    init_subscriber(subscriber);

    let configuration = get_configuration().expect("Failed to read configuration.");

    let app = Application::build(configuration.clone()).await?;
    let app_task = tokio::spawn(app.run_until_stopped());

    let worker_task = tokio::spawn(run_worker_until_stopped(configuration));

    tokio::select! {
        _ = app_task => (),
        _ = worker_task => (),
    };

    Ok(())
}
