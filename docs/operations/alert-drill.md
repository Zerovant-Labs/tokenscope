# Alert drill and local notification receiver

`scripts/ops-drill.py` proves, on one machine, that an alert rule fires, Alertmanager routes it and a notice reaches a receiver, and that the resolution arrives too. It needs Prometheus and Alertmanager binaries (Alertmanager releases carry `sha256sums.txt`; verify the download against it).

```sh
python3 scripts/ops-drill.py --prometheus $(which prometheus) --alertmanager PATH/alertmanager \
  --promtool $(which promtool) --amtool PATH/amtool
```

It starts a stand-in metrics target, Prometheus with the repository's [`web-rules.yml`](../../deploy/operations/prometheus/web-rules.yml), Alertmanager with [`alertmanager-local.yml`](../../deploy/operations/prometheus/alertmanager-local.yml), and the local receiver (`scripts/local-notify-receiver.py`, loopback only, a JSON-lines mailbox). Only timers are shortened: WebUnreachable's `for` hold and Alertmanager's grouping timers. The drill stops the target, requires the firing notice, restarts it, and requires the resolved notice. It stops only what it started.

Run on 2026-12-19 with Prometheus from Homebrew and Alertmanager 0.35.1 (official darwin-arm64 build, checksum verified): the rules, Prometheus config and Alertmanager config were accepted by `promtool` and `amtool`, `WebUnreachable` fired and was delivered, and its resolution was delivered.

**Not shown:** a real mailbox or pager (none exists; do not claim one until it is provisioned and tested, see [support mailbox](support-mailbox.md)); delivery off this machine; any other rule firing; the alert on a real service (the earlier [staging run](staging-monitoring-run.md) did the unreachable case against the real Web stack, without Alertmanager); PostgreSQL and OpenBao metrics.
