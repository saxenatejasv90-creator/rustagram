# Rustagram Demo Script (2–3 minutes)

1. **Repo & history** — Show `git log --oneline` with the milestone commits from initial Axum +
   SQLite setup through auth, range streaming, UI, and bundled media.
2. **Start the app** — Run `cargo run` (auto-migrates SQLite and seeds demo users/content on first boot).
3. **Login** — Open `http://127.0.0.1:3000/login`, click the **alice** quick-fill chip
   (`password123`), and sign in.
4. **Stories** — Open the Alice/Bob/Carol story bubbles; show the animated progress bar and the ring
   turning grey after viewing.
5. **Home feed** — Scroll the feed, tap a video to pause/play, toggle mute, double-tap to trigger the
   heart burst, like a post, bookmark it, and add an inline comment.
6. **Reels** — Switch to `/reels`, scroll through the full-screen 720×1280 clips, tap to pause, and
   open the comment sheet.
7. **Explore & search** — Go to `/explore`, search for `carol`, follow `dave`, and hover over grid
   tiles to preview clips from their instant JPEG posters.
8. **Profile** — Visit `/u/alice`, open **Edit profile**, change the bio and avatar, and switch
   between Posts, Reels, and Saved tabs.
9. **Upload** — Go to `/upload`, choose a local MP4 (for example `static/videos/reel_01.mp4`), add a
   caption, submit, and show it playing via HTTP Range streaming.
10. **Notifications** — Open `/notifications`, show the unread badge, and click **Mark all read**.
11. **Range check** — `curl -s -D - -o /dev/null -H 'Range: bytes=0-1023' http://127.0.0.1:3000/static/videos/reel_01.mp4`
    and point out `206 Partial Content` + `Content-Range`.
12. **Tests** — Run `cargo test` to confirm the health/range, social-flow, and upload tests pass.
