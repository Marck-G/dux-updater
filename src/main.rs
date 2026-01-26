use tracing::info;

mod config;
mod curl;

#[tokio::main]
async fn main() {
    // init tracing
    tracing_subscriber::fmt::SubscriberBuilder::default()
        .with_target(true)
        .with_max_level(tracing::Level::INFO)
        .with_thread_ids(false)
        .with_thread_names(false)
        .with_ansi(true)
        .with_writer(std::io::stdout)
        .init();
    info!("Starting duckdns updater");
    info!("Config: {:#?}", config::get_config());
    // local cron
    let refresh_rate = config::get_config().refresh_rate;
    let mut interval = tokio::time::interval(tokio::time::Duration::from_secs(refresh_rate));

    loop {
        info!("Waiting for next iteration");
        interval.tick().await;
        curl::curl().await;
    }
}
