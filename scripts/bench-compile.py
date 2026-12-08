#!/usr/bin/env python3
"""خط پایه‌ی سرعت کامپایل ققنوس.

سه برنامه‌ی مصنوعی با ۱٬۰۰۰، ۱۰٬۰۰۰ و ۱۰۰٬۰۰۰ خط می‌سازد، هر یک را با
`ghoghnoos check` و `ghoghnoos build` می‌سنجد، برنامه‌ی ساخته‌شده را اجرا می‌کند و
خروجی مفسر را با خروجی بومی مقایسه می‌کند. نتیجه را هم روی استاندارد خروجی و هم با
`--append` به `bench/compile-results.txt` می‌نویسد.

اجرا: python3 scripts/bench-compile.py [--append] [--reps N]
"""

import argparse
import os
import re
import statistics
import subprocess
import sys
import tempfile
import time
from datetime import datetime, timezone

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
BIN = os.path.join(ROOT, "bin", "ghoghnoos")
RESULTS = os.path.join(ROOT, "bench", "compile-results.txt")

SIZES = [1000, 10000, 100000]


def make_program(path, n_lines):
    """برنامه‌ای با `n_lines` خط: هر بلوک ۱۰ تابع تازه می‌سازد و در پایان همه را صدا می‌زند."""
    lines = []
    lines.append("var total = 0")
    lines.append("")
    fns = max(1, n_lines // 4)
    for i in range(fns):
        lines.append("fn f%d(x: Int) -> Int:" % i)
        lines.append("    return x * %d + %d" % (i % 97 + 1, i))
        lines.append("")
    for i in range(fns):
        lines.append("total = total + f%d(%d)" % (i, i))
    lines.append("print(total)")
    with open(path, "w", encoding="utf-8") as f:
        f.write("\n".join(lines) + "\n")
    return len(lines), fns


def run(cmd, reps):
    """کمینه‌ی `reps` اجرا را برمی‌گرداند (کمینه پایدارتر از میانگین است)."""
    times = []
    out = None
    for _ in range(reps):
        t0 = time.perf_counter()
        p = subprocess.run(cmd, capture_output=True, text=True)
        dt = time.perf_counter() - t0
        if p.returncode != 0:
            raise SystemExit("شکست: %s\n%s" % (" ".join(cmd), p.stderr[:400]))
        times.append(dt)
        out = p.stdout
    return min(times), times, out


def git_version():
    try:
        return subprocess.run(
            ["git", "-C", ROOT, "rev-parse", "--short", "HEAD"],
            capture_output=True, text=True, check=True).stdout.strip()
    except Exception:
        return "?"


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--append", action="store_true", help="نتیجه را به bench/compile-results.txt بیفزا")
    ap.add_argument("--reps", type=int, default=3, help="تعداد تکرار هر اندازه‌گیری (پیش‌فرض ۳)")
    args = ap.parse_args()

    if not os.path.exists(BIN):
        raise SystemExit("نبود %s — نخست bash scripts/build.sh" % BIN)

    lines_out = []
    lines_out.append("=== خط پایه‌ی سرعت کامپایل ققنوس ===")
    lines_out.append("تاریخ: %s | نسخه‌ی git: %s | CPU: %s هسته" % (
        datetime.now().strftime("%Y-%m-%d %H:%M"), git_version(), os.cpu_count()))
    lines_out.append("بدون کامپایل افزایشی و موازی؛ هر ساخت کامل است. هر عدد کمینه‌ی %d اجرا." % args.reps)

    with tempfile.TemporaryDirectory() as tmp:
        for n in SIZES:
            src = os.path.join(tmp, "prog%d.gh" % n)
            n_lines, fns = make_program(src, n)
            size_mb = os.path.getsize(src) / (1024 * 1024)

            t_check, _, _ = run([BIN, "check", src], args.reps)
            out_bin = os.path.join(tmp, "prog%d" % n)
            t_build, _, _ = run([BIN, "build", src, "-o", out_bin], args.reps)
            size_kb = os.path.getsize(out_bin) / 1024

            t_run, _, out_native = run([out_bin], 1)
            _, _, out_interp = run([BIN, "interp", src], 1)
            same = out_native == out_interp

            lines_out.append("")
            lines_out.append("اندازه: %s خط (%s تابع، %.1f مگابایت سورس)" % (
                "{:,}".format(n_lines), "{:,}".format(fns), size_mb))
            lines_out.append("  check : %.3f ثانیه  → %s خط/ثانیه" % (
                t_check, "{:,}".format(int(n_lines / t_check))))
            lines_out.append("  build : %.3f ثانیه  → %s خط/ثانیه  | خروجی %d کیلوبایت" % (
                t_build, "{:,}".format(int(n_lines / t_build)), size_kb))
            lines_out.append("  اجرا  : %.3f ثانیه | خروجی بومی و مفسر %s (%s)" % (
                t_run, "یکسان است" if same else "یکسان نیست", out_native.strip()[:40]))

    text = "\n".join(lines_out)
    print(text)
    if args.append:
        os.makedirs(os.path.dirname(RESULTS), exist_ok=True)
        with open(RESULTS, "a", encoding="utf-8") as f:
            f.write("\n\n" + text + "\n")
        print("\nافزوده شد به %s" % os.path.relpath(RESULTS, ROOT))


if __name__ == "__main__":
    main()
