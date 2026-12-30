#!/usr/bin/env bash
set -euo pipefail

# Download 12 royalty-free vertical stock videos from Mixkit (Mixkit Free Video License)
# and normalize them to lightweight 720x1280 H.264 MP4s with faststart for local streaming.

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
OUT_DIR="${1:-$ROOT_DIR/static/videos}"
TMP_DL="$(mktemp -d "${TMPDIR:-/tmp}/rustagram-stock.XXXXXX")"
trap 'rm -rf "$TMP_DL"' EXIT

mkdir -p "$OUT_DIR" "$OUT_DIR/uploads"

CLIPS=(
  "reel_01.mp4|1170|8"
  "reel_02.mp4|51500|8"
  "reel_03.mp4|1188|8"
  "reel_04.mp4|51501|8"
  "reel_05.mp4|1214|8"
  "reel_06.mp4|1181|8"
  "post_01.mp4|1197|8"
  "post_02.mp4|1168|8"
  "post_03.mp4|1164|8"
  "story_01.mp4|1191|6"
  "story_02.mp4|1186|6"
  "story_03.mp4|1183|6"
)

for entry in "${CLIPS[@]}"; do
  IFS='|' read -r filename id maxdur <<< "$entry"
  raw="$TMP_DL/${id}.mp4"
  out="$OUT_DIR/$filename"

  url720="https://assets.mixkit.co/videos/${id}/${id}-720.mp4"
  url360="https://assets.mixkit.co/videos/${id}/${id}-360.mp4"

  echo "Downloading $filename (Mixkit #$id) ..."
  if curl -fsSL --retry 2 -m 30 -o "$raw" "$url720" 2>/dev/null; then
    src_q="720p"
  elif curl -fsSL --retry 2 -m 30 -o "$raw" "$url360"; then
    src_q="360p"
  else
    echo "  FAILED to download Mixkit #$id, keeping existing $filename" >&2
    continue
  fi

  # Normalize to crisp vertical 720x1280 MP4, trimmed to <= maxdur seconds, faststart for Range seeking
  ffmpeg -hide_banner -loglevel error -y \
    -i "$raw" \
    -t "$maxdur" \
    -vf "scale=720:1280:force_original_aspect_ratio=increase,crop=720:1280,setsar=1" \
    -c:v libx264 -preset veryfast -crf 24 -pix_fmt yuv420p \
    -movflags +faststart \
    -an \
    "$out"

  size=$(wc -c < "$out" | tr -d ' ')
  echo "  ready: $filename (src=$src_q, ${size} bytes, <=${maxdur}s 720x1280)"
done

echo "Done! Stock vertical videos saved in $OUT_DIR."
