# TLS termination for the HTTP provider

O15. The provider has no native TLS ([service access](service-access.md)), so TLS ends at a proxy in front of it. The owner approved **TLS 1.2 as the minimum and TLS 1.3 preferred** on 2026-12-18. This page is the configuration to use; it is not a deployment and no certificate exists. Web's sandbox demonstrated TLS 1.2 and 1.3 for its own service ([Web #36 record](../planning/register-reconciliation.md)); that is separate from this provider.

## Requirements
- The proxy terminates TLS and authenticates the caller. The provider stays on loopback and never listens on a non-loopback address.
- Protocols: TLS 1.3 and TLS 1.2 only. No SSLv3, TLS 1.0 or 1.1.
- TLS 1.2 uses only forward-secret AEAD suites (ECDHE with AES-GCM or ChaCha20-Poly1305). TLS 1.3 uses its defaults.
- HTTP redirects to HTTPS; HSTS is set once the certificate is real.
- The bearer token travels only inside TLS. The proxy never logs `Authorization`.
- Certificates come from a certificate authority the owner chooses. A local development certificate must never be used for anything reachable by another person.

## Proxy fragment (nginx)

```nginx
server {
    listen 443 ssl;
    http2 on;
    server_name <controlled domain>;
    ssl_certificate     /etc/tokenscope/tls/fullchain.pem;   # outside the repository
    ssl_certificate_key /etc/tokenscope/tls/privkey.pem;     # mode 600, outside the repository
    ssl_protocols TLSv1.2 TLSv1.3;
    ssl_ciphers ECDHE-ECDSA-AES128-GCM-SHA256:ECDHE-RSA-AES128-GCM-SHA256:ECDHE-ECDSA-AES256-GCM-SHA384:ECDHE-RSA-AES256-GCM-SHA384:ECDHE-ECDSA-CHACHA20-POLY1305:ECDHE-RSA-CHACHA20-POLY1305;
    ssl_prefer_server_ciphers off;
    ssl_session_tickets off;
    add_header Strict-Transport-Security "max-age=31536000" always;
    location / {
        proxy_pass http://127.0.0.1:8787;
        proxy_set_header Host $host;
    }
}
```

## Check it
After a real certificate exists, from another machine: `openssl s_client -connect <host>:443 -tls1_1` must fail, `-tls1_2` and `-tls1_3` must succeed, and the monitor must still read `/api/ready` through the proxy. Record the result, the date and the tool versions. Until then this is a configuration, not evidence.

## Customer-record service (staging profile)

The same rules apply to the Web customer-record service, which listens on loopback port 41901 and has no native TLS. The proxy fragment is [`deploy/operations/staging/nginx-web.conf`](../../deploy/operations/staging/nginx-web.conf). It differs from the provider fragment in one way: `/v1/metrics` and `/v1/health/ready` are not exposed through the proxy (they return 404). Prometheus scrapes the loopback port directly with the monitoring token ([`web-staging.yml`](../../deploy/operations/prometheus/web-staging.yml)), and the alert rules are in [`web-rules.yml`](../../deploy/operations/prometheus/web-rules.yml). The metric names come from the service's own contract (`services/customer-api/monitoring.md` in the Web repository); the rules use only those names.

**Checked on 2026-12-18 on one machine, with nginx 1.31.11 and a throwaway self-signed certificate, in front of a stub backend, not the real service:** `nginx -t` passes; the proxy completes TLS 1.2 (ECDHE-RSA-AES256-GCM-SHA384) and TLS 1.3; a TLS 1.1 handshake is refused by the server with a protocol-version alert; `/` reaches the backend; `/v1/metrics` and `/v1/health/ready` return 404 through the proxy; plain HTTP on the TLS port is rejected with 400. `promtool check config` and `check rules` pass for the staging scrape file and its 9 rules.

**Not checked:** a real certificate (none exists), a real domain, a browser, HSTS on a real name, the real service behind the proxy under load, Prometheus actually scraping a running Web service, or any alert firing. The alert thresholds are provisional internal values. The provider and Web staging profiles still need a production host before any of this is a deployment.
