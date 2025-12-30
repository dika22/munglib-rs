use opentelemetry::{KeyValue, global};
use opentelemetry_otlp::WithExportConfig;
use opentelemetry_sdk::{
    Resource, propagation::TraceContextPropagator, runtime, trace as sdktrace,
};
use tracing_subscriber::{Registry, layer::SubscriberExt, util::SubscriberInitExt};

pub fn init(url: &str, service_name: &str) {
    global::set_text_map_propagator(TraceContextPropagator::new());

    let tracer =
        opentelemetry_otlp::new_pipeline()
            .tracing()
            .with_exporter(
                opentelemetry_otlp::new_exporter()
                    .tonic()
                    .with_endpoint(url),
            )
            .with_trace_config(sdktrace::config().with_resource(Resource::new(vec![
                KeyValue::new("service.name", service_name.to_string()),
            ])))
            .install_batch(runtime::Tokio)
            .expect("pipeline install error");

    let telemetry = tracing_opentelemetry::layer().with_tracer(tracer);

    // Initialize the subscriber
    // We use EnvFilter to allow configuration via RUST_LOG env var
    // e.g. RUST_LOG=info
    let env_filter = tracing_subscriber::EnvFilter::try_from_default_env()
        .unwrap_or_else(|_| tracing_subscriber::EnvFilter::new("info"));

    let subscriber = Registry::default()
        .with(env_filter)
        .with(telemetry)
        .with(tracing_subscriber::fmt::layer());

    subscriber.init();
}
