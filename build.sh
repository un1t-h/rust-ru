#!/usr/bin/env bash
# Собирает course.html из src/course-head.html + src/chapters/ch*.html + src/course-foot.html.
# Готовые HTML-файлы самодостаточны и открываются двойным щелчком; этот скрипт нужен
# только если вы правите главы в src/ и хотите пересобрать course.html.
set -euo pipefail
cd "$(dirname "$0")"

out="course.html"
tmp="$(mktemp)"
cat src/course-head.html > "$tmp"
for f in $(ls src/chapters/ch*.html | sort); do
  cat "$f" >> "$tmp"
  printf '\n' >> "$tmp"
done
cat src/course-foot.html >> "$tmp"
mv "$tmp" "$out"
chmod 644 "$out"

n=$(grep -c 'class="ch"' "$out")
echo "Собрано $out: $n глав, $(wc -c < "$out") байт"
