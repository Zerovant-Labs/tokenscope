# Local monitoring templates (O18)

Inert templates for running the [local monitor](../../../scripts/monitor-service.py) as a background service on one machine.
**Nothing applies them, no hosted system is provisioned, and they promise no uptime.** Thresholds and severities are the
owner-approved baseline in [`alerts.yaml`](../alerts.yaml); alerts are appended to a local file and sent nowhere.

| File | For |
| --- | --- |
| `tokenscope-monitor.service` | A systemd user unit on Linux |
| `com.tokenscope.monitor.plist` | A launchd agent on macOS |
| `monitor.env.example` | Settings, with an empty token. Copy it to a private path with mode 600 |

The token is never in a template or a command line (a command line is visible to other users); the monitor reads it from the
environment. Before use, replace each `/path/to` and confirm with `python3 scripts/monitor-service.py --url URL --once`.
A hosted monitoring system, a notification channel and an uptime target are separate owner decisions that have not been made.
