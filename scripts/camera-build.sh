#!/usr/bin/env bash
# GhOGhNOOS language — GhOGhNOOS license (LICENSE)
# Camera (G2907): the build in the two steps the compiler needs (see D-104: the seed compiler must know a function before the
# compiler's own source may call it).
#   step 1: prelude.qq has the camera functions and builtins.qq lists them  -> build, and the result becomes the new seed
#   step 2: builtin_calls.qq (the interpreter) gets the calls to them        -> build, and the result becomes the new seed
# Nothing is lost if a step fails: the files before this change are in _backup/2026-11-11-camera/ (and in git).
#   bash scripts/camera-build.sh
set -eu
cd "$(dirname "$0")/.."

echo "== step 1: build with the camera functions in the prelude and the table"
bash scripts/build.sh --update-bootstrap

f=language/compiler/builtin_calls.qq
if grep -q '"camera_open"' "$f"; then
    echo "== step 2: builtin_calls.qq already has the camera calls"
else
    echo "== step 2: the interpreter calls (builtin_calls.qq)"
    tmp="$(mktemp)"
    while IFS= read -r line || [ -n "$line" ]; do
        printf '%s\n' "$line" >> "$tmp"
        if [ "$line" = '        return vstr(udp_peer())' ]; then
            cat >> "$tmp" <<'EOF'
    if name == "camera_open":
        return vint(camera_open(a[0].s))
    if name == "camera_frame":
        return vstr(camera_frame(a[0].i, a[1].i))
    if name == "camera_width":
        return vint(camera_width(a[0].i))
    if name == "camera_height":
        return vint(camera_height(a[0].i))
    if name == "camera_name":
        return vstr(camera_name(a[0].i))
    if name == "camera_close":
        camera_close(a[0].i)
        return vunit()
    if name == "yuyv_to_rgb":
        return vstr(yuyv_to_rgb(a[0].s, a[1].i, a[2].i))
EOF
        fi
    done < "$f"
    if ! grep -q '"camera_open"' "$tmp"; then
        rm -f "$tmp"
        echo "STOP: the line after which the calls go was not found in $f"
        exit 1
    fi
    mv "$tmp" "$f"
    bash scripts/build.sh --update-bootstrap
fi

echo "== camera tests (no camera is opened)"
bash scripts/camera-test.sh
echo "== all tests"
bash scripts/ci.sh
echo "the camera calls are built; for a real camera: QQ_CAMERA_LIVE=1 bash scripts/camera-test.sh"
