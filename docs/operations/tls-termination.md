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
