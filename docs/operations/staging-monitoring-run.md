# Monitoring and TLS run against the staging bring-up

A local run on 2026-12-19 of the [monitoring rules](../../deploy/operations/prometheus/web-rules.yml), the [staging scrape file](../../deploy/operations/prometheus/web-staging.yml) and the [TLS front](tls-termination.md) against the Web staging bring-up (Web PR #48, merge `22640f9`). macOS arm64, loopback only, synthetic data, disposable keys, a throwaway certificate, Prometheus and nginx from Homebrew. It is a rehearsal of the wiring, not a deployment, and it was run once.

## Result

- **Scrape.** Prometheus scraped the customer API at `127.0.0.1:41901/v1/metrics` with the monitoring token read from a file, and Keycloak at `127.0.0.1:41090/metrics`. Both targets were up. `promtool` accepted the config and the nine rules.
- **Rules.** Every metric name the nine rules use is published by the API (checked by name against a live scrape). All rules evaluated healthy and none fired on a healthy stack.
- **Alert.** Stopping the API made `WebUnreachable` pending after about 20 s and firing after the 90 s hold. Restarting it cleared that alert and fired `WebRestarted`, as the rules say.
- **TLS front.** The repository's `nginx-web.conf`, with only the listen port, certificate paths and temporary directories changed, passed `nginx -t`. Through it, `/v1/health/live` returned 200 over HTTP/2 with the HSTS header; `/v1/health/ready` and `/v1/metrics` returned 404, while the same two paths returned 200 direct to the service with the token. TLS 1.1 was refused.

## What this does not show

- Alertmanager was not run, so no notification was sent or routed. `web-staging.yml` still lists `127.0.0.1:9093` as the Alertmanager target.
- Keycloak is scraped here with a job that is not in `web-staging.yml`: `job_name: keycloak`, `metrics_path: /metrics`, target `127.0.0.1:41090`. Add it to a deployed scrape file when Keycloak is run for real.
- PostgreSQL publishes no metrics (no exporter runs) and OpenBao's metrics need a token that was not provisioned, so neither is monitored. `WebNotReady`, `WebRecordWritesFailing` and the backup alerts only cover what the API reports about them.
- Nothing about a real host, a real certificate, a real network or load. The certificate was self-signed and lasted one day.
- No external review.

## Reproduce

Run the Web staging bring-up (`node staging/bringup.mjs up`, `seed`, `link`) from a checkout of Web at or after `22640f9`. Scrape with a copy of `web-staging.yml` whose `credentials_file` points at the staging `config/metrics.token`. Run nginx with a copy of `nginx-web.conf` and a certificate you generate. Stop only what you started (`node staging/bringup.mjs down`).
