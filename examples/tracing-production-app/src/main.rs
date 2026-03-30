use std::time::{Duration, Instant};

use anyhow::{Context, Result, anyhow};
use tokio::time::{sleep, timeout};
use tracing::{Instrument, debug, info, info_span, instrument, warn};

mod config;
mod logging;

use crate::{
    config::AppSettings,
    logging::{LogRotation, LoggingConfig},
};

#[derive(Debug, Clone)]
struct SimulatedRequest {
    request_id: &'static str,
    method: &'static str,
    route: &'static str,
    user_id: Option<&'static str>,
}

impl SimulatedRequest {
    const fn new(
        request_id: &'static str,
        method: &'static str,
        route: &'static str,
        user_id: Option<&'static str>,
    ) -> Self {
        Self {
            request_id,
            method,
            route,
            user_id,
        }
    }
}

#[derive(Debug, Clone)]
struct UserProfile {
    user_id: String,
    plan: &'static str,
    credit_score: u16,
}

#[tokio::main]
async fn main() -> Result<()> {
    let _guard = logging::init_with_config(LoggingConfig {
        filter: std::env::var("RUST_LOG")
            .unwrap_or_else(|_| "info,tracing_production_app=debug".to_string()),
        file_rotation: LogRotation::Hourly,
        ..LoggingConfig::default()
    })?;

    let settings = AppSettings::load()?;

    info!(
        app_name = %settings.application.name,
        app_env = %settings.application.environment,
        app_instance = %settings.application.instance_id,
        app_public_url = %settings.application.public_url,
        server_host = %settings.server.host,
        server_port = settings.server.port,
        "service booted"
    );

    let metrics_handle =
        tokio::spawn(background_metrics_loop().instrument(info_span!("metrics.loop")));

    run_simulated_server(&settings).await?;

    metrics_handle.abort();
    info!("service shutdown complete");
    Ok(())
}

#[instrument(
    name = "server.run",
    skip(settings),
    fields(
        app_name = %settings.application.name,
        app_env = %settings.application.environment
    )
)]
async fn run_simulated_server(settings: &AppSettings) -> Result<()> {
    let requests = [
        SimulatedRequest::new("req-1001", "GET", "/health", None),
        SimulatedRequest::new("req-1002", "GET", "/users/:id", Some("u-42")),
        SimulatedRequest::new("req-1003", "POST", "/users/:id/refresh", Some("u-42")),
        SimulatedRequest::new("req-1004", "GET", "/users/:id", Some("u-404")),
    ];

    for request in requests {
        let span = info_span!(
            "http.request",
            request_id = request.request_id,
            http_method = request.method,
            http_route = request.route,
            user_id = tracing::field::Empty
        );

        if let Err(error) = handle_request(settings, request).instrument(span).await {
            warn!(error = %error, "request finished with application error");
        }
    }

    Ok(())
}

#[instrument(
    name = "request.handle",
    err,
    skip(settings, request),
    fields(
        request_id = request.request_id,
        http_method = request.method,
        http_route = request.route,
        user_id = tracing::field::Empty
    )
)]
async fn handle_request(settings: &AppSettings, request: SimulatedRequest) -> Result<()> {
    if let Some(user_id) = request.user_id {
        tracing::Span::current().record("user_id", tracing::field::display(user_id));
    }

    let started_at = Instant::now();
    info!("accepted request");

    if request.route == "/health" {
        sleep(Duration::from_millis(20)).await;
        info!(
            latency_ms = started_at.elapsed().as_millis() as u64,
            status_code = 200,
            "health check completed"
        );
        return Ok(());
    }

    let user_id = request
        .user_id
        .context("user_id is required for business routes")?;

    let profile = timeout(
        Duration::from_secs(settings.server.request_timeout_secs),
        load_user_profile(user_id),
    )
    .await
    .context("database task timed out")??;

    let body = render_response(&request, &profile).await?;
    publish_audit_event(&request, &profile).await?;

    info!(
        latency_ms = started_at.elapsed().as_millis() as u64,
        status_code = 200,
        response_bytes = body.len(),
        "request completed"
    );

    Ok(())
}

#[instrument(
    name = "db.load_user_profile",
    err,
    fields(db_system = "postgres", db_operation = "select", user_id = %user_id)
)]
async fn load_user_profile(user_id: &str) -> Result<UserProfile> {
    let started_at = Instant::now();
    debug!("checking connection from pool");
    sleep(Duration::from_millis(80)).await;

    if user_id == "u-404" {
        return Err(anyhow!("user profile was not found"));
    }

    let elapsed = started_at.elapsed();
    if elapsed > Duration::from_millis(50) {
        warn!(elapsed_ms = elapsed.as_millis() as u64, "slow database query");
    }

    Ok(UserProfile {
        user_id: user_id.to_string(),
        plan: if user_id == "u-42" { "enterprise" } else { "free" },
        credit_score: 784,
    })
}

#[instrument(
    name = "response.render",
    err,
    skip(request, profile),
    fields(request_id = request.request_id, user_id = %profile.user_id)
)]
async fn render_response(request: &SimulatedRequest, profile: &UserProfile) -> Result<String> {
    let cache_key = format!("user-profile:{}", profile.user_id);
    let cache_span = info_span!("cache.refresh", cache_key = %cache_key);

    let cache_task = tokio::spawn(
        async move {
            sleep(Duration::from_millis(25)).await;
            debug!("cache refresh finished");
            Ok::<(), anyhow::Error>(())
        }
        .instrument(cache_span),
    );

    sleep(Duration::from_millis(40)).await;
    cache_task.await.context("cache task join failed")??;

    Ok(serde_json::json!({
        "request_id": request.request_id,
        "user_id": profile.user_id,
        "plan": profile.plan,
        "credit_score": profile.credit_score,
    })
    .to_string())
}

#[instrument(
    name = "audit.publish",
    err,
    skip(request, profile),
    fields(
        request_id = request.request_id,
        user_id = %profile.user_id,
        event_name = "user.accessed"
    )
)]
async fn publish_audit_event(
    request: &SimulatedRequest,
    profile: &UserProfile,
) -> Result<()> {
    sleep(Duration::from_millis(15)).await;

    info!(
        messaging_system = "kafka",
        topic = "user-audit",
        route = request.route,
        plan = profile.plan,
        "audit event published"
    );

    Ok(())
}

#[instrument(name = "metrics.loop")]
async fn background_metrics_loop() {
    for snapshot in 1..=3 {
        sleep(Duration::from_millis(150)).await;
        info!(
            snapshot,
            active_workers = 4,
            queue_depth = 2,
            memory_mb = 96,
            "metrics snapshot emitted"
        );
    }
}
