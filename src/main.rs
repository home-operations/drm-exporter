//! drm-exporter — a Prometheus exporter for Intel and AMD GPU metrics.
//!
//! Discovers DRM GPUs through `qmlib`, then on a fixed interval refreshes their
//! stats and records them as OpenTelemetry gauges, exposed on a Prometheus
//! `/metrics` endpoint (plus `/healthz` and `/readyz`). See [`metrics`] for the exported series,
//! [`telemetry`] for the OTel→Prometheus wiring, and [`cli`] for the flags.

// `pub` in a binary exports nothing (there are no downstream crates), so a `pub`
// item unused within the crate is dead code the default `dead_code` lint misses.
// Opt into the rust 1.97 lint that flags it; CI's `-D warnings` makes it an error.
#![warn(dead_code_pub_in_binary)]

mod cli;
mod collector;
mod metrics;
mod sample;
mod telemetry;

use std::net::SocketAddr;
use std::sync::mpsc::{self, RecvTimeoutError};
use std::thread;
use std::time::Duration;

use anyhow::{Context, Result};
use axum::Router;
use axum::http::header::CONTENT_TYPE;
use axum::routing::get;
use clap::Parser;
use prometheus::Registry;
use tokio::net::TcpListener;
use tracing::{info, warn};
use tracing_subscriber::EnvFilter;
use tracing_subscriber::filter::LevelFilter;

use crate::cli::Args;
use crate::collector::{Collector, Options};
use crate::metrics::Metrics;
use crate::telemetry::{Telemetry, render};

// Use mimalloc as the global allocator, matching the org's other Rust service
// (kopiur). This is a long-running per-node DaemonSet; glibc's malloc is slow to
// hand freed pages back to the OS, so even modest periodic allocation can let RSS
// drift above the working set, while mimalloc decays dirty pages back. The gain
// is smaller than on an allocation-heavy server, but it is near-free here:
// mimalloc links statically (nothing added to the distroless library closure) and
// builds with the C compiler already present in the image.
#[global_allocator]
static GLOBAL: mimalloc::MiMalloc = mimalloc::MiMalloc;

/// Version stamped at build time — the release image passes `DRM_EXPORTER_VERSION`
/// (the release tag) as a build env var; local builds fall back to the crate
/// version.
pub(crate) const VERSION: &str = match option_env!("DRM_EXPORTER_VERSION") {
    Some(v) => v,
    None => env!("CARGO_PKG_VERSION"),
};

fn main() -> Result<()> {
    let args = Args::parse();
    init_tracing();

    info!(version = VERSION, "starting drm-exporter");

    // Build the OTel meter + Prometheus exporter, then serve /metrics + health
    // on a background thread (the refresh loop owns the main thread).
    let telemetry = Telemetry::new().context("initializing metrics")?;
    let metrics = Metrics::new(telemetry.meter());

    let addr = SocketAddr::new(args.address, args.port);
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .context("building the HTTP server runtime")?;
    let listener = runtime
        .block_on(TcpListener::bind(addr))
        .with_context(|| format!("binding the metrics HTTP listener on {addr}"))?;
    let app = router(telemetry.registry());
    thread::spawn(move || runtime.block_on(async { axum::serve(listener, app).await }));

    let mut collector = Collector::new(&Options {
        devices: args.devices.clone(),
        driver_options: args.driver_options.clone(),
    })
    .context("initializing the GPU collector")?;

    info!(%addr, interval_seconds = args.interval_seconds, "serving GPU metrics on /metrics");

    run(&mut collector, &metrics, args.interval())?;
    telemetry.shutdown();
    Ok(())
}

/// Serve the Prometheus exposition on every path except the health
/// endpoints, which return `OK`. `/healthz` (liveness) and `/readyz`
/// (readiness) follow the org pair standard — aliases here, the exporter has
/// no serving condition beyond being up.
fn router(registry: Registry) -> Router {
    let health = || async { "OK" };
    Router::new()
        .route("/healthz", get(health))
        .route("/readyz", get(health))
        .fallback(|| async move {
            (
                [(CONTENT_TYPE, "text/plain; version=0.0.4")],
                render(&registry),
            )
        })
}

/// Refresh-and-record loop, exiting cleanly on SIGINT/SIGTERM so Kubernetes sees
/// a graceful shutdown.
fn run(collector: &mut Collector, metrics: &Metrics, interval: Duration) -> Result<()> {
    let (tx, rx) = mpsc::channel();
    ctrlc::set_handler(move || {
        let _ = tx.send(()); // a failed send just means we already signalled
    })
    .context("installing the termination signal handler")?;

    loop {
        match collector.collect() {
            Ok(samples) => metrics.record(&samples),
            // A transient read error (e.g. a perf-counter hiccup) shouldn't kill
            // the exporter; log it and keep serving the last good values.
            Err(err) => warn!(error = %err, "GPU stats refresh failed; serving stale metrics"),
        }

        // Wait one interval, waking immediately on a signal. A timeout means
        // it's time for the next refresh; anything else (a signal, or the
        // sender being dropped) ends the loop.
        if !matches!(rx.recv_timeout(interval), Err(RecvTimeoutError::Timeout)) {
            break;
        }
    }

    info!("received termination signal, shutting down");
    Ok(())
}

/// Initialize tracing. `RUST_LOG` controls verbosity, defaulting to `info` and
/// keeping that floor even when `RUST_LOG` targets a specific module (so our own
/// logs survive e.g. `RUST_LOG=qmlib=debug`); invalid directives are ignored
/// rather than aborting startup. The fmt subscriber's `tracing-log` bridge also
/// captures `qmlib`'s `log` records.
fn init_tracing() {
    let filter = EnvFilter::builder()
        .with_default_directive(LevelFilter::INFO.into())
        .from_env_lossy();
    tracing_subscriber::fmt()
        .with_env_filter(filter)
        .with_target(false)
        .init();
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::{Read, Write};
    use std::net::TcpStream;

    fn request(addr: SocketAddr, path: &str) -> String {
        let mut stream = TcpStream::connect(addr).expect("connect");
        stream
            .set_read_timeout(Some(Duration::from_secs(5)))
            .expect("set read timeout");
        write!(
            stream,
            "GET {path} HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\n\r\n"
        )
        .expect("send request");
        let mut response = String::new();
        stream.read_to_string(&mut response).expect("read response");
        response
    }

    #[test]
    fn serves_health_endpoints_and_metrics_on_every_other_path() {
        let registry = Registry::new();
        let gauge = prometheus::Gauge::new("drm_probe", "probe").expect("gauge");
        registry.register(Box::new(gauge)).expect("register");

        let runtime = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .expect("runtime");
        let listener = runtime
            .block_on(TcpListener::bind("127.0.0.1:0"))
            .expect("bind");
        let addr = listener.local_addr().expect("local addr");
        let app = router(registry);
        thread::spawn(move || runtime.block_on(async { axum::serve(listener, app).await }));

        for path in ["/healthz", "/readyz"] {
            let response = request(addr, path);
            assert!(response.starts_with("HTTP/1.1 200 OK\r\n"), "{response}");
            assert!(response.ends_with("\r\n\r\nOK"), "{response}");
        }
        for path in ["/metrics", "/", "/anything/else"] {
            let response = request(addr, path);
            assert!(response.starts_with("HTTP/1.1 200 OK\r\n"), "{response}");
            assert!(
                response.contains("content-type: text/plain; version=0.0.4\r\n"),
                "{response}"
            );
            assert!(response.contains("drm_probe 0"), "{response}");
        }
    }
}
