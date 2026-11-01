#!/usr/bin/env python3
"""اندازه‌گیری سرعت کامپایل ققنوس روی برنامه‌های مصنوعی بزرگ (خط پایه‌ی واقعی)."""
import argparse
import datetime
import os
import resource
import subprocess
import sys
import tempfile
import time

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
BIN = os.path.join(ROOT, "target", "release", "qoqnoos")
LINES_PER_FUNC = 7
TIMEOUT = 600


def gen(n_lines):
    n = max(2, n_lines // LINES_PER_FUNC)
    out = []
    for i in range(n):
        out.append("fn f%d(x: Int) -> Int:" % i)
        if i == 0:
            out.append("    let a = x * 3 + 1")
        else:
            out.append("    let a = f%d(x + 1) * 3 + 1" % (i // 2))
        out.append("    let b = a % 1000003")
        out.append("    if b > 500000:")
        out.append("        return b - 7")
        out.append("    return b + %d" % (i % 13))
        out.append("")
    step = max(1, n // 200)
    out.append("var total = 0")
    for i in range(0, n, step):
        out.append("total = (total + f%d(%d)) %% 1000003" % (i, i % 97))
    out.append("print(total)")
    return "\n".join(out) + "\n", n


def run(args, timeout=TIMEOUT):
    t0 = time.perf_counter()
    try:
        p = subprocess.run(args, stdout=subprocess.PIPE, stderr=subprocess.PIPE, timeout=timeout)
    except subprocess.TimeoutExpired:
        return None, time.perf_counter() - t0, "timeout"
    return p.returncode, time.perf_counter() - t0, (p.stdout + p.stderr).decode("utf-8", "replace")


def rate(lines, secs):
    return "%s خط/ثانیه" % format(int(lines / secs), ",") if secs > 0 else "-"


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--sizes", default="1000,10000,100000")
    ap.add_argument("--big", action="store_true", help="افزودن اندازه‌ی ۱ میلیون خط")
    a = ap.parse_args()
    if not os.path.exists(BIN):
        sys.exit("باینری ساخته نشده است: cargo build --release")
    sizes = [int(s) for s in a.sizes.split(",") if s.strip()]
    if a.big:
        sizes.append(1000000)

    try:
        rev = subprocess.run(["git", "rev-parse", "--short", "HEAD"], cwd=ROOT,
                             stdout=subprocess.PIPE, stderr=subprocess.DEVNULL).stdout.decode().strip()
    except OSError:
        rev = "?"
    print("=== خط پایه‌ی سرعت کامپایل ققنوس (کامپایلر بذر) ===")
    print("تاریخ: %s | نسخه‌ی git: %s | CPU: %s هسته" % (datetime.datetime.now().strftime("%Y-%m-%d %H:%M"), rev, os.cpu_count()))
    print("بدون کامپایل افزایشی و موازی؛ هر ساخت کامل است.")
    tmp = tempfile.mkdtemp(prefix="qoqnoos_bench_")
    bad = 0
    for size in sizes:
        src, nfuncs = gen(size)
        path = os.path.join(tmp, "b%d.qq" % size)
        with open(path, "w", encoding="utf-8") as f:
            f.write(src)
        lines = src.count("\n")
        exe = os.path.join(tmp, "b%d" % size)
        print()
        print("اندازه: %s خط (%s تابع، %.1f مگابایت سورس)" % (format(lines, ","), format(nfuncs, ","), len(src.encode()) / 1e6))

        rc, t_check, out = run([BIN, "check", path])
        if rc != 0:
            print("  check : ناموفق (کد %s) %s" % (rc, out[-300:].strip()))
            bad += 1
            continue
        print("  check : %.3f ثانیه  → %s" % (t_check, rate(lines, t_check)))

        rc, t_build, out = run([BIN, "build", path, "-o", exe])
        if rc != 0:
            print("  build : ناموفق (کد %s) %s" % (rc, out[-300:].strip()))
            bad += 1
            continue
        exe_kb = os.path.getsize(exe) / 1024.0
        print("  build : %.3f ثانیه  → %s  | خروجی %.0f کیلوبایت" % (t_build, rate(lines, t_build), exe_kb))

        rc_n, t_run, out_n = run([exe], 60)
        rc_i, t_int, out_i = run([BIN, "run", path], 120)
        if rc_n == 0 and rc_i == 0 and out_n.strip() == out_i.strip():
            print("  اجرا  : %.3f ثانیه | خروجی بومی و مفسر یکسان است (%s)" % (t_run, out_n.strip()))
        else:
            print("  اجرا  : **تفاوت یا خطا** بومی(کد %s): %s | مفسر(کد %s): %s" % (rc_n, out_n.strip()[:80], rc_i, out_i.strip()[:80]))
            bad += 1
        peak_mb = resource.getrusage(resource.RUSAGE_CHILDREN).ru_maxrss / 1024.0
        print("  حافظه‌ی اوج (بزرگ‌ترین فرایند فرزند تا اینجا): %.0f مگابایت" % peak_mb)
    print()
    print("پایان. موارد ناموفق: %d" % bad)
    return 1 if bad else 0


if __name__ == "__main__":
    sys.exit(main())
