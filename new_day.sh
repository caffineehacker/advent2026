#!/usr/bin/env bash
set -euo pipefail

DAY_ARG="${1:-$(date -d tomorrow +%d)}"
DAY_INT=$((10#$DAY_ARG))
printf -v DAY_OF_MONTH "%02d" "$DAY_INT"
DAY="day$DAY_OF_MONTH"

if [ -d "$DAY" ]; then
    echo "Error: $DAY already exists." >&2
    exit 1
fi

cp -R template "$DAY"
cd "$DAY"
sed -i "s/\"daytodo\"/\"$DAY\"/g" Cargo.toml
cargo test

rm -f src/data.txt
# Download puzzle input
aoc d -y 2026 -d "$DAY_INT" -I -i ./src/data.txt
# Print puzzle
aoc read -y 2026 -d "$DAY_INT"