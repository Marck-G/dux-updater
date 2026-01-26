use tracing::{debug, info};

use crate::config;

pub async fn curl() {
    // build the url for each domain
    let url = format!(
        "{}?domains={}&token={}&ip=",
        config::get_config().duckdns_url,
        config::get_config().domains.join(","),
        config::get_config().duckdns_token
    );
    debug!("URL: {}", url);
    let response = reqwest::get(&url).await.unwrap();
    let response_text = response.text().await.unwrap();
    info!("Response: {}", response_text);
}
