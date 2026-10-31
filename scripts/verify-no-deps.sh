#!/usr/bin/env bash
# بررسی می‌کند Cargo.toml هیچ وابستگی خارجی ندارد
cd "$(dirname "$0")/.."
ok=0
for f in $(find . -name Cargo.toml -not -path "./target/*"); do
    sec="$(awk '/^\[(dependencies|dev-dependencies|build-dependencies)\]/{p=1;next} /^\[/{p=0} p&&NF&&$0!~/^#/{print}' "$f")"
    if [ -n "$sec" ]; then
        echo "وابستگی خارجی در $f:"
        echo "$sec"
        ok=1
    fi
done
[ $ok -eq 0 ] && echo "هیچ وابستگی خارجی پیدا نشد"
exit $ok
