#!/bin/sh
set -eu
ROOT=$(cd "$(dirname "$0")/.." && pwd)
exec python3 "$ROOT/scripts/bootstrap-components.py" --fixtures
