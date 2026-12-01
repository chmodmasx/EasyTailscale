#!/usr/bin/env bash
set -euo pipefail
binary="$(realpath "$1")"
output="$(realpath "$2")"
mkdir -p "$output"
pid=""
failed=0
cleanup() {
  if [[ -n "$pid" ]]; then
    kill "$pid" 2>/dev/null || true
    wait "$pid" 2>/dev/null || true
  fi
}
trap cleanup EXIT
for theme in light dark; do
  for page in devices qr; do
    EASYTAILSCALE_SMOKE_THEME="$theme" EASYTAILSCALE_SMOKE_PAGE="$page" "$binary" --preview &
    pid=$!
    window=""
    for _ in $(seq 1 100); do
      kill -0 "$pid"
      window="$(xdotool search --onlyvisible --pid "$pid" 2>/dev/null | head -n 1 || true)"
      [[ -n "$window" ]] && break
      sleep 0.1
    done
    [[ -n "$window" ]]
    sleep 1
    import -window "$window" "$output/$page-$theme.png"
    echo "X11 captured $page-$theme"
    if [[ "$page" == qr ]]; then
      if decoded="$(zbarimg --quiet --raw "$output/$page-$theme.png")" &&
         [[ "$decoded" == "https://example.invalid/easy-tailscale-smoke" ]]; then
        echo "X11 QR $theme: PASS"
      else
        echo "X11 QR $theme: FAIL" >&2
        failed=1
      fi
    fi
    cleanup
    pid=""
  done
done
exit "$failed"
