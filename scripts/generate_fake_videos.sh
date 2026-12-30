#!/usr/bin/env bash
set -euo pipefail

# Generate 12 vertical 720x1280 placeholder MP4 videos using ffmpeg only.
# No external downloads or copyrighted assets.

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
OUT_DIR="${1:-$ROOT_DIR/static/videos}"
mkdir -p "$OUT_DIR" "$OUT_DIR/uploads"

if ! command -v ffmpeg >/dev/null 2>&1; then
  echo "error: ffmpeg is required but not found in PATH" >&2
  exit 1
fi

# Pick a bundled/system TrueType font that works on Termux, Android, Ubuntu, and macOS.
FONT_FILE=""
for candidate in \
  "/data/user/0/ai.antigem/files/usr/share/fonts/TTF/DejaVuSans-Bold.ttf" \
  "/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf" \
  "/usr/share/fonts/TTF/DejaVuSans-Bold.ttf" \
  "/system/fonts/Roboto-Regular.ttf" \
  "/System/Library/Fonts/Helvetica.ttc"; do
  if [ -f "$candidate" ]; then
    FONT_FILE="$candidate"
    break
  fi
done

if [ -z "$FONT_FILE" ]; then
  echo "warning: no TTF font found, drawtext will rely on fontconfig default" >&2
  FONT_ARG=""
else
  FONT_ARG="fontfile=${FONT_FILE}:"
fi

# Format: filename|title|subtitle|c0|c1|duration_seconds
VIDEOS=(
  "reel_01.mp4|Fake Reel 01|Sunset Loop in Rust|0xff5f6d|0xffc371|6"
  "reel_02.mp4|Fake Reel 02|Neon Pulse Demo|0x2193b0|0x6dd5ed|6"
  "reel_03.mp4|Fake Reel 03|Midnight Synth Wave|0x654ea3|0xeaafc8|6"
  "reel_04.mp4|Fake Reel 04|Emerald Motion Test|0x11998e|0x38ef7d|6"
  "reel_05.mp4|Fake Reel 05|Electric Horizon|0x3a7bd5|0x00d2ff|6"
  "reel_06.mp4|Fake Reel 06|Coral Reef Drift|0xee0979|0xff6a00|6"
  "post_01.mp4|Fake Post 01|Morning Coffee Loop|0x8e2de2|0x4a00e0|6"
  "post_02.mp4|Fake Post 02|City Lights Test|0xf12711|0xf5af19|6"
  "post_03.mp4|Fake Post 03|Ocean Breeze Clip|0x136a8a|0x267871|6"
  "story_01.mp4|Fake Story 01|Alice Check-In|0xfc466b|0x3f5efb|5"
  "story_02.mp4|Fake Story 02|Bob Behind The Scenes|0x00b09b|0x96c93d|5"
  "story_03.mp4|Fake Story 03|Carol Studio Update|0xf7971e|0xffd200|5"
)

echo "Generating ${#VIDEOS[@]} fake vertical MP4 videos into $OUT_DIR ..."

for entry in "${VIDEOS[@]}"; do
  IFS='|' read -r filename title subtitle c0 c1 dur <<< "$entry"
  out="$OUT_DIR/$filename"
  if [ -f "$out" ] && [ "${FORCE_REGEN:-0}" != "1" ]; then
    echo "  skip (exists): $filename"
    continue
  fi

  # Animated diagonal gradient + drifting translucent blocks + animated progress bar + crisp title text
  filter_complex="[0:v]drawbox=x=0:y=1160:w=720:h=10:color=white@0.25:t=fill,\
drawtext=${FONT_ARG}text='RUSTAGRAM DEMO':fontcolor=white@0.78:fontsize=26:x=(w-text_w)/2:y=150,\
drawtext=${FONT_ARG}text='${title}':fontcolor=white:fontsize=66:x=(w-text_w)/2:y=(h-text_h)/2-40:shadowcolor=black@0.35:shadowx=3:shadowy=4,\
drawtext=${FONT_ARG}text='${subtitle}':fontcolor=white@0.92:fontsize=34:x=(w-text_w)/2:y=(h/2)+48:shadowcolor=black@0.3:shadowx=2:shadowy=2,\
drawtext=${FONT_ARG}text='%{pts\:hms}':fontcolor=white@0.85:fontsize=28:x=(w-text_w)/2:y=1100[bg];\
[bg][1:v]overlay=x='mod(t*130,W+160)-160':y='260+80*sin(t*1.6)':shortest=1[tmp1];\
[tmp1][2:v]overlay=x='W-mod(t*110,W+120)':y='880+60*cos(t*1.3)':shortest=1[tmp2];\
[tmp2][3:v]overlay=x='-720+720*(t/${dur})':y=1160:shortest=1,crop=720:1280:0:0[v]"

  ffmpeg -hide_banner -loglevel error -y \
    -f lavfi -i "gradients=s=720x1280:r=24:d=${dur}:c0=${c0}:c1=${c1}:speed=0.06:type=linear" \
    -f lavfi -i "color=c=white@0.20:s=150x150:r=24:d=${dur},format=rgba" \
    -f lavfi -i "color=c=white@0.15:s=110x110:r=24:d=${dur},format=rgba" \
    -f lavfi -i "color=c=white@0.90:s=720x10:r=24:d=${dur},format=rgba" \
    -filter_complex "$filter_complex" \
    -map "[v]" \
    -c:v libx264 -preset veryfast -crf 28 -pix_fmt yuv420p \
    -movflags +faststart \
    -an "$out"

  size=$(wc -c < "$out" | tr -d ' ')
  echo "  created: $filename (${size} bytes, ${dur}s 720x1280)"
done

echo "Done! All fake videos are ready in $OUT_DIR."
