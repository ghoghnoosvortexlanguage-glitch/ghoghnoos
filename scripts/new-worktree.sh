#!/usr/bin/env bash
# ساخت پوشه‌ی کاری جدا برای کار موازی (هر نشست Claude Code یک worktree)
set -euo pipefail
cd "$(dirname "$0")/.."
[ $# -ge 1 ] || { echo "استفاده: scripts/new-worktree.sh <اسم-شاخه>"; exit 1; }
git rev-parse --git-dir >/dev/null 2>&1 || { echo "اینجا مخزن git نیست؛ اول git init و یک کامیت"; exit 1; }
dir="../$(basename "$PWD")-$1"
git worktree add "$dir" -b "$1"
echo "پوشه‌ی جدید: $dir (شاخه‌ی $1)"
echo "در آن پوشه یک نشست جدید Claude Code باز کن."
