use munglib::init;
use std::time::Duration;
use tokio::time::sleep;
use tracing::{info, instrument};

#[instrument]
async fn do_work() {
    info!("Doing some work...");
    sleep(Duration::from_millis(100)).await;
    info!("Work done!");
}

#[tokio::main]
async fn main() {
    init("http://localhost:4317", "example-service");

    info!("Starting service...");
    do_work().await;
    info!("Service finished.");

    // Allow some time for metrics/traces to be exported
    sleep(Duration::from_secs(2)).await;
}
