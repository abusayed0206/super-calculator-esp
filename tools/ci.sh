#!/usr/bin/env bash
# Builds and tests the pushed commit on GitHub, then deletes the run.
# The ROMs go there encrypted, with a new password each time, through a temporary Cloudflare
# tunnel that serves this one file. The log and the pictures come back to target/ci.
set -euo pipefail
cd "$(dirname "$0")/.."
roms=${SUPERCALC_ROMS:-../super-calculator/roms}
out=target/ci
work=$(mktemp -d)
pids=()
finish() {
  for pid in "${pids[@]}"; do kill "$pid" 2>/dev/null || true; done
  rm -rf "$work"
  gh secret delete ROM_URL 2>/dev/null || true
  gh secret delete ROM_KEY 2>/dev/null || true
}
trap finish EXIT

files=()
for id in $(sed -n 's/^ *"\([a-z0-9-]*\)",\{0,1\}$/\1/p; s/.*model("\([a-z0-9-]*\)".*/\1/p' calc-core/src/models.rs | sort -u); do
  [ -f "$roms/$id/guest.bin" ] && files+=("$id/guest.bin" "$id/face.png")
done
echo "$((${#files[@]} / 2)) calculators"
# The tests of the emulator crate cover all its models. These files are small.
for id in $(tail -n +2 crates/vintage/models.csv | cut -d, -f1); do
  case " ${files[*]} " in *" $id/guest.bin "*) ;; *) files+=("$id/guest.bin") ;; esac
done
export ROM_KEY=$(openssl rand -hex 32)
name=$(openssl rand -hex 16)
tar cz -C "$roms" "${files[@]}" | openssl enc -aes-256-cbc -pbkdf2 -pass env:ROM_KEY -out "$work/$name"

python -I tools/serve.py "$work/$name" > "$work/port" &
pids+=($!)
until [ -s "$work/port" ]; do sleep 0.2; done
cloudflared tunnel --no-autoupdate --url "http://127.0.0.1:$(tr -d '\r\n' < "$work/port")" 2> "$work/tunnel" &
pids+=($!)
for _ in $(seq 60); do
  url=$(grep -oE 'https://[a-z0-9.-]+\.trycloudflare\.com' "$work/tunnel" | head -1 || true)
  [ -n "$url" ] && break
  sleep 1
done
[ -n "$url" ] || { cat "$work/tunnel"; exit 1; }

printf %s "$url/$name" | gh secret set ROM_URL
printf %s "$ROM_KEY" | gh secret set ROM_KEY
gh workflow run ci.yml --ref "$(git branch --show-current)"
sleep 6
run=$(gh run list -w ci.yml -L 1 --json databaseId --jq '.[0].databaseId')
echo "run $run"
gh run watch "$run" -i 10 > /dev/null || true
rm -rf "$out"; mkdir -p "$out"
gh run view "$run" --json jobs --jq '.jobs[] | .name + ": " + .conclusion, (.steps[] | select(.conclusion == "failure") | "  failed: " + .name)' | tee "$out/summary.txt"
gh run view "$run" --log > "$out/log.txt" || true
for name in screens board; do
  if gh run download "$run" -n "$name" -D "$work/$name" 2>/dev/null; then
    openssl enc -d -aes-256-cbc -pbkdf2 -pass env:ROM_KEY -in "$work/$name/$name.enc" | tar xz -C "$out"
  fi
done
mkdir -p app
for name in simulator firmware; do
  gh run download "$run" -n "$name" -D "$work/app" 2>/dev/null || echo "no $name"
done
cp "$work"/app/* app/ || echo "Close the simulator, then run this again"
# Keep the run when the log is missing, or the result would be lost.
[ -s "$out/log.txt" ] && gh run delete "$run"
