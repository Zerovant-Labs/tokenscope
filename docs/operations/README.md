# Operations runbooks

Planning revision TS-R2-7CB93BB6-P01 (D09). **No hosted service exists; nothing here is deployed.** These
cover a local or private provider and the repositories. Private operational secrets, contacts and
incident records never belong in this repository.

| Topic | Document |
| --- | --- |
| Deployment boundary and access | [service-access](service-access.md) · [service boundary decision](../decisions/service-boundary.md) |
| Workload isolation | [workload-isolation](workload-isolation.md) |
| Resource limits and measurements (retention of workload data: none persisted) | [workload-limits](workload-limits.md) |
| Secrets, rotation, revocation | [secret-management](secret-management.md) |
| Alert drill, local notification receiver | [alert-drill](alert-drill.md) · `scripts/ops-drill.py` · `scripts/local-notify-receiver.py` |
| Readiness, metrics, local alerting | [service-readiness](service-readiness.md) · `scripts/monitor-service.py` |
| Incident response, roles, recovery | [incident-response](incident-response.md) |
| Incident exercise (planned, not held) | [incident-exercise](incident-exercise.md) · `scripts/check-exercise-record.py` |
| Customer communication | [customer-support](customer-support.md) |
| Customer governance, monitoring and incident playbooks (internal synthetic) | [customer-playbooks](customer-playbooks.md) |
| Recovery drill (V23, internal synthetic) | [recovery-drill](recovery-drill.md) |
| Private support mailbox requirements and synthetic workflow (O25) | [support-mailbox](support-mailbox.md) |

Retention and recovery for the provider are in [incident-response](incident-response.md#retention-and-recovery).
Customer metadata retention, restore and audit belong to Web (`services/customer-api`), which is synthetic only.
