#!/usr/bin/env bash
# Entry point for the canonical check: the suite lives one level up in run_tests.sh.
# Keeps `bash scripts/run_tests.sh` working and preserves its exit status.
set -o pipefail
exec bash "$(dirname "$0")/../run_tests.sh" "$@"
