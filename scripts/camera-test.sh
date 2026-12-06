#!/usr/bin/env bash
# GhOGhNOOS language — GhOGhNOOS license (LICENSE)
# Tests of the camera calls. Without a camera only the checks that need none run.
#   bash scripts/camera-test.sh                      (no camera is opened)
#   GH_CAMERA_LIVE=1 bash scripts/camera-test.sh     (opens /dev/video0: your camera light will turn on)
set -u
cd "$(dirname "$0")/.."
BIN=./bin/ghoghnoos
out="$("$BIN" run language/tests/camera/vectors_camera.gh 2>&1)"
echo "$out"
if echo "$out" | grep -q FAIL || ! echo "$out" | grep -q PASS; then
    echo "FAIL  camera"
    exit 1
fi
echo "PASS  camera: $(echo "$out" | grep -c PASS) checks"
