#!/usr/bin/env fish
if not set -q argv[1]
    printf "Usage: %s 24 (or any other day in the format XX)\n" (status -f)
    exit 1
end

printf "Setting up day %s\n" $argv[1]

set day_in inputs/$argv[1].in
set day_rs src/bin/$argv[1].rs

touch $day_in
cp src/template.rs $day_rs

hx $day_rs $day_in
