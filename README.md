# munglib

A common telemetry library for Rust services providing standardized setup for OpenTelemetry (OTEL), Jaeger tracing, and logging.

## Features

- OpenTelemetry integration with OTLP exporter
- Jaeger-compatible tracing
- Structured logging via `tracing` crate
- Configurable OTLP endpoint

## Installation

Add `munglib` to your `Cargo.toml`:

```toml
[dependencies]
munglib = { path = "../munglib" }  # or publish to crates.io/private registry
tokio = { version = "1", features = ["full"] }
tracing = "0.1"
```

## Usage

```rust
use munglib::init;
use tracing::{info, instrument};

#[instrument]
async fn do_work() {
    info!("Doing some work...");
}

#[tokio::main]
async fn main() {
    // Initialize telemetry with OTLP endpoint and service name
    init("http://localhost:4317", "my-service");

    info!("Starting service...");
    do_work().await;
    info!("Service finished.");
}
```

## Configuration

The `init` function accepts two parameters:

| Parameter      | Description                                      |
| -------------- | ------------------------------------------------ |
| `url`          | OTLP endpoint URL (e.g., `http://localhost:4317`) |
| `service_name` | Name of your service for tracing                 |

### Environment Variables

You can control log levels using the `RUST_LOG` environment variable:

```bash
RUST_LOG=info cargo run
RUST_LOG=debug cargo run
RUST_LOG=my_service=trace cargo run
```

## Running Jaeger Locally

To visualize traces, run Jaeger with OTLP support:

```bash
docker run -d --name jaeger \
  -e COLLECTOR_OTLP_ENABLED=true \
  -p 16686:16686 \
  -p 4317:4317 \
  jaegertracing/all-in-one:latest
```

Then open [http://localhost:16686](http://localhost:16686) to view traces.

## License

MIT
