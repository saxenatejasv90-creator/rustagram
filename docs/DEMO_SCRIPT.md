# Rustagram Demo Script (2–3 Minutes)

1. **Repo & Milestones** — Show `git log --oneline` showing clean milestone commits 1 through 9.
2. **Start App** — Run `cargo run` (auto-migrates SQLite and seeds demo users/videos on first boot).
3. **Login** — Open `http://127.0.0.1:3000/login`, click the **alice** quick-fill chip (`password123`), sign in.
4. **Stories** — Click Alice/Bob/Carol story bubbles at the top; show the animated progress bar and ring turning gray after viewing.
5. **Home Feed** — Scroll the feed, tap a video to pause/play, toggle mute, hit ❤️ Like, and add an inline comment.
6. **Reels** — Switch to `/reels`, vertically scroll through full-screen looping fake videos (`Fake Reel 01`–`06`), tap to pause, open comment sheet overlay.
7. **Explore & Search** — Go to `/explore`, type `carol` in search, follow `dave`, hover over grid tiles to preview clips.
8. **Profile** — Visit `/u/alice`, open **Edit profile**, update bio and pick a different placeholder avatar.
9. **Upload** — Go to `/upload`, pick any local MP4 (`static/videos/reel_01.mp4`), add a caption, submit, and show it playing via HTTP Range streaming.
10. **Notifications** — Open `/notifications`, show unread activity badge, click **Mark all read**.
11. **Tests** — Run `cargo test` in terminal to confirm health, HTTP range, auth, feed, like, comment, follow, search, stories, and notifications pass.
