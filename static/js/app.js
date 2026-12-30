window.Rustagram = (() => {
  const me = () => window.__RUSTAGRAM_USER__;
  const SAVED_KEY = "rustagram_saved_posts";
  const VERIFIED_USERS = new Set(["alice", "bob", "carol"]);

  const IC = {
    heart: `<svg class="ic" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M16.792 3.904A4.989 4.989 0 0 1 21.5 9.122c0 3.072-2.652 4.959-5.197 7.222-2.512 2.243-3.865 3.469-4.303 3.752-.477-.309-2.143-1.823-4.303-3.752C5.141 14.072 2.5 12.167 2.5 9.122a4.989 4.989 0 0 1 4.708-5.218 4.21 4.21 0 0 1 3.675 1.941c.84 1.175.98 1.763 1.12 1.763s.278-.588 1.11-1.766a4.17 4.17 0 0 1 3.679-1.938Z"/></svg>`,
    heartFill: `<svg class="ic" viewBox="0 0 24 24" aria-hidden="true"><path fill="currentColor" d="M16.792 3.904A4.989 4.989 0 0 1 21.5 9.122c0 3.072-2.652 4.959-5.197 7.222-2.512 2.243-3.865 3.469-4.303 3.752-.477-.309-2.143-1.823-4.303-3.752C5.141 14.072 2.5 12.167 2.5 9.122a4.989 4.989 0 0 1 4.708-5.218 4.21 4.21 0 0 1 3.675 1.941c.84 1.175.98 1.763 1.12 1.763s.278-.588 1.11-1.766a4.17 4.17 0 0 1 3.679-1.938Z"/></svg>`,
    comment: `<svg class="ic" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linejoin="round" aria-hidden="true"><path d="M20.656 17.008a9.993 9.993 0 1 0-3.59 3.615L22 22Z"/></svg>`,
    commentFill: `<svg class="ic ic-sm" viewBox="0 0 24 24" aria-hidden="true"><path fill="currentColor" d="M20.656 17.008a9.993 9.993 0 1 0-3.59 3.615L22 22Z"/></svg>`,
    share: `<svg class="ic" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M22 3 9.218 10.083M11.698 20.334 22 3.001H2l7.218 7.083 2.48 10.25Z"/></svg>`,
    bookmark: `<svg class="ic" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><polygon points="20 21 12 13.44 4 21 4 3 20 3 20 21"/></svg>`,
    bookmarkFill: `<svg class="ic" viewBox="0 0 24 24" aria-hidden="true"><path fill="currentColor" d="M20 22a.999.999 0 0 1-.687-.273L12 14.815l-7.313 6.912A1 1 0 0 1 3 21V3a1 1 0 0 1 1-1h16a1 1 0 0 1 1 1v18a1 1 0 0 1-1 1Z"/></svg>`,
    more: `<svg class="ic ic-sm" viewBox="0 0 24 24" aria-hidden="true"><circle cx="12" cy="12" r="1.6" fill="currentColor"/><circle cx="6" cy="12" r="1.6" fill="currentColor"/><circle cx="18" cy="12" r="1.6" fill="currentColor"/></svg>`,
    volOff: `<svg class="ic ic-sm" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M11 5 6 9H2v6h4l5 4V5Z"/><path d="m22 9-6 6M16 9l6 6"/></svg>`,
    volOn: `<svg class="ic ic-sm" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M11 5 6 9H2v6h4l5 4V5Z"/><path d="M15.54 8.46a5 5 0 0 1 0 7.07M19.07 4.93a10 10 0 0 1 0 14.14"/></svg>`,
    reelBadge: `<svg class="ic ic-sm" viewBox="0 0 24 24" aria-hidden="true"><path fill="currentColor" d="M17.002 2H7a5 5 0 0 0-5 5v10a5 5 0 0 0 5 5h10a5 5 0 0 0 5-5V7a5 5 0 0 0-5-5ZM9.7 16.6V10.4a.8.8 0 0 1 1.22-.68l5.1 3.1a.8.8 0 0 1 0 1.36l-5.1 3.1a.8.8 0 0 1-1.22-.68Z"/></svg>`,
    grid: `<svg class="ic" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" aria-hidden="true"><rect x="3" y="3" width="18" height="18"/><path d="M9 3v18M15 3v18M3 9h18M3 15h18"/></svg>`,
    play: `<svg class="ic" viewBox="0 0 24 24" aria-hidden="true"><path fill="currentColor" d="M8 5.14v13.72a1 1 0 0 0 1.5.86l11-6.86a1 1 0 0 0 0-1.72l-11-6.86A1 1 0 0 0 8 5.14Z"/></svg>`,
    pause: `<svg class="ic ic-sm" viewBox="0 0 24 24" aria-hidden="true"><rect x="6" y="4" width="4" height="16" rx="1" fill="currentColor"/><rect x="14" y="4" width="4" height="16" rx="1" fill="currentColor"/></svg>`,
    music: `<svg class="ic ic-xs" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M9 18V5l12-2v13"/><circle cx="6" cy="18" r="3"/><circle cx="18" cy="16" r="3"/></svg>`,
    verified: `<svg class="verified-ic" viewBox="0 0 24 24" aria-label="Verified"><path fill="currentColor" d="M12 2l2.4 2.1 3.2-.3.9 3.1 2.8 1.6-.9 3.1.9 3.1-2.8 1.6-.9 3.1-3.2-.3L12 22l-2.4-2.1-3.2.3-.9-3.1-2.8-1.6.9-3.1-.9-3.1 2.8-1.6.9-3.1 3.2.3L12 2Z"/><path d="m8.8 12.2 2.2 2.2 4.5-4.7" fill="none" stroke="#fff" stroke-width="2.1" stroke-linecap="round" stroke-linejoin="round"/></svg>`,
  };

  const esc = (s) =>
    String(s ?? "")
      .replace(/&/g, "&amp;")
      .replace(/</g, "&lt;")
      .replace(/>/g, "&gt;")
      .replace(/"/g, "&quot;")
      .replace(/'/g, "&#39;");

  const verifiedBadge = (username) =>
    VERIFIED_USERS.has(String(username || "").toLowerCase()) ? IC.verified : "";

  const fmtFollowers = (n) => `${n} ${n === 1 ? "follower" : "followers"}`;

  const posterAttr = (videoUrl) => {
    const m = /^\/static\/videos\/([a-z]+_\d+)\.mp4$/i.exec(String(videoUrl || ""));
    return m ? `poster="/static/posters/${m[1]}.jpg"` : "";
  };

  const relTime = (iso) => {
    const diff = Math.max(0, (Date.now() - new Date(iso).getTime()) / 1000);
    if (diff < 60) return "now";
    if (diff < 3600) return `${Math.floor(diff / 60)}m`;
    if (diff < 86400) return `${Math.floor(diff / 3600)}h`;
    if (diff < 604800) return `${Math.floor(diff / 86400)}d`;
    return `${Math.floor(diff / 604800)}w`;
  };

  function getSavedSet() {
    try {
      return new Set(JSON.parse(localStorage.getItem(SAVED_KEY) || "[]"));
    } catch (_) {
      return new Set();
    }
  }
  function toggleSaved(postId, btn) {
    const set = getSavedSet();
    const saved = set.has(postId);
    if (saved) set.delete(postId);
    else set.add(postId);
    localStorage.setItem(SAVED_KEY, JSON.stringify([...set]));
    if (btn) {
      btn.innerHTML = saved ? IC.bookmark : IC.bookmarkFill;
      btn.setAttribute("aria-label", saved ? "Save" : "Unsave");
    }
    toast(saved ? "Removed from saved" : "Saved");
  }

  function toast(msg) {
    const el = document.getElementById("toast");
    if (!el) return;
    el.textContent = msg;
    el.classList.remove("hidden");
    clearTimeout(toast._t);
    toast._t = setTimeout(() => el.classList.add("hidden"), 2200);
  }

  async function api(url, opts = {}) {
    const headers = Object.assign({}, opts.headers || {});
    if (opts.json !== undefined) {
      headers["Content-Type"] = "application/json";
      opts.body = JSON.stringify(opts.json);
      delete opts.json;
    }
    const res = await fetch(url, Object.assign({ credentials: "same-origin" }, opts, { headers }));
    let data = null;
    try { data = await res.json(); } catch (_) {}
    if (!res.ok) {
      throw new Error((data && data.error) || `Request failed (${res.status})`);
    }
    return data;
  }

  function copyPostLink(postId) {
    const url = `${window.location.origin}/posts/${postId}`;
    if (navigator.clipboard && navigator.clipboard.writeText) {
      navigator.clipboard.writeText(url).then(() => toast("Link copied")).catch(() => toast(url));
    } else {
      toast(url);
    }
  }

  function triggerHeartBurst(container) {
    const burst = document.createElement("div");
    burst.className = "heart-burst";
    burst.innerHTML = IC.heartFill;
    container.appendChild(burst);
    setTimeout(() => burst.remove(), 750);
  }

  function bindCommentSubmitEnable(form) {
    const input = form.querySelector("input");
    const btn = form.querySelector("button[type='submit']");
    if (!input || !btn) return;
    const sync = () => { btn.disabled = !input.value.trim(); };
    input.addEventListener("input", sync);
    sync();
  }

  function initChrome() {
    const moreBtn = document.getElementById("more-btn");
    const popover = document.getElementById("more-popover");
    if (moreBtn && popover) {
      moreBtn.addEventListener("click", (e) => {
        e.stopPropagation();
        const open = popover.classList.toggle("hidden") === false;
        moreBtn.setAttribute("aria-expanded", String(open));
      });
      document.addEventListener("click", (e) => {
        if (!e.target.closest(".more-menu-wrap")) {
          popover.classList.add("hidden");
          moreBtn.setAttribute("aria-expanded", "false");
        }
      });
    }

    document.getElementById("theme-toggle")?.addEventListener("click", () => {
      const cur = document.documentElement.getAttribute("data-theme") || "dark";
      const next = cur === "dark" ? "light" : "dark";
      document.documentElement.setAttribute("data-theme", next);
      localStorage.setItem("rustagram_theme", next);
      popover?.classList.add("hidden");
    });

    document.getElementById("logout-btn")?.addEventListener("click", async () => {
      await api("/api/auth/logout", { method: "POST" });
      window.location.href = "/login";
    });
  }

  function updateUnreadBadges(count) {
    const desktop = document.getElementById("nav-unread-badge");
    const mobile = document.getElementById("mobile-unread-dot");
    if (desktop) {
      desktop.textContent = String(count);
      desktop.classList.toggle("hidden", count <= 0);
    }
    if (mobile) mobile.classList.toggle("hidden", count <= 0);
  }

  // --- Comments Sheet ---
  let activeCommentPostId = null;
  let activeCommentCallback = null;

  async function openCommentsModal(postId, onAdded) {
    activeCommentPostId = postId;
    activeCommentCallback = onAdded;
    const modal = document.getElementById("comments-modal");
    const list = document.getElementById("modal-comments-list");
    modal.classList.remove("hidden");
    modal.setAttribute("aria-hidden", "false");
    list.innerHTML = `<div class="loading-pill">Loading comments</div>`;
    try {
      const data = await api(`/api/posts/${postId}/comments`);
      renderCommentsInto(list, data.comments);
    } catch (e) {
      list.innerHTML = `<div class="alert-error">${esc(e.message)}</div>`;
    }
  }

  function renderCommentsInto(container, comments) {
    if (!comments.length) {
      container.innerHTML = `<p class="muted small" style="text-align:center;padding:24px 0">No comments yet</p>`;
      return;
    }
    container.innerHTML = comments
      .map(
        (c) => `
      <div class="user-row" style="align-items:flex-start">
        <a href="/u/${esc(c.username)}"><img src="${esc(c.avatar_url)}" class="avatar-xs" alt="${esc(c.username)}"></a>
        <div class="user-row-info">
          <div class="comment-line">
            <a href="/u/${esc(c.username)}"><strong>${esc(c.username)}${verifiedBadge(c.username)}</strong></a>${esc(c.body)}
          </div>
          <span class="muted tiny">${relTime(c.created_at)}</span>
        </div>
      </div>`
      )
      .join("");
  }

  function openOptionsModal(post) {
    const modal = document.getElementById("options-modal");
    const card = document.getElementById("options-card");
    card.innerHTML = `
      <a href="/posts/${post.id}" class="option-row bold">Go to post</a>
      <a href="/u/${esc(post.username)}" class="option-row">About @${esc(post.username)}</a>
      <button type="button" class="option-row" data-opt-copy>Copy link</button>
      <button type="button" class="option-row" data-close-options>Cancel</button>`;
    modal.classList.remove("hidden");
    card.querySelector("[data-opt-copy]")?.addEventListener("click", () => {
      copyPostLink(post.id);
      modal.classList.add("hidden");
    });
    card.querySelector("[data-close-options]")?.addEventListener("click", () => modal.classList.add("hidden"));
  }

  function bindGlobalModals() {
    document.querySelectorAll("[data-close-comments]").forEach((el) =>
      el.addEventListener("click", () => document.getElementById("comments-modal")?.classList.add("hidden"))
    );
    document.querySelectorAll("[data-close-options]").forEach((el) =>
      el.addEventListener("click", () => document.getElementById("options-modal")?.classList.add("hidden"))
    );
    const modalForm = document.getElementById("modal-comment-form");
    if (modalForm) {
      bindCommentSubmitEnable(modalForm);
      modalForm.addEventListener("submit", async (e) => {
        e.preventDefault();
        if (!activeCommentPostId) return;
        const input = document.getElementById("modal-comment-input");
        const body = input.value.trim();
        if (!body) return;
        try {
          const res = await api(`/api/posts/${activeCommentPostId}/comments`, {
            method: "POST",
            json: { body },
          });
          input.value = "";
          modalForm.querySelector("button[type='submit']").disabled = true;
          const data = await api(`/api/posts/${activeCommentPostId}/comments`);
          renderCommentsInto(document.getElementById("modal-comments-list"), data.comments);
          if (activeCommentCallback) activeCommentCallback(res.comments_count, res.comment);
        } catch (err) {
          toast(err.message);
        }
      });
    }
  }

  // --- Stories Viewer ---
  let storyGroups = [];
  let activeGroupIdx = 0;
  let activeStoryIdx = 0;
  let storyPaused = false;
  let storyMuted = true;

  function openStoryGroup(idx) {
    activeGroupIdx = idx;
    activeStoryIdx = 0;
    storyPaused = false;
    document.getElementById("story-modal").classList.remove("hidden");
    showActiveStory();
  }

  function renderStoryPeek(el, idx) {
    if (!el) return;
    const g = storyGroups[idx];
    if (!g) {
      el.classList.add("hidden");
      el.innerHTML = "";
      return;
    }
    el.classList.remove("hidden");
    el.innerHTML = `
      <video src="${esc(g.stories[0].media_url)}" ${posterAttr(g.stories[0].media_url)} muted playsinline preload="metadata"></video>
      <div class="story-peek-meta">
        <img src="${esc(g.avatar_url)}" alt="${esc(g.username)}">
        <span>${esc(g.username)}</span>
      </div>`;
    el.onclick = () => openStoryGroup(idx);
  }

  async function showActiveStory() {
    const group = storyGroups[activeGroupIdx];
    if (!group) return closeStory();
    const story = group.stories[activeStoryIdx];
    if (!story) return closeStory();

    document.getElementById("story-avatar").src = group.avatar_url;
    document.getElementById("story-username").textContent = group.username;
    document.getElementById("story-author-link").href = `/u/${encodeURIComponent(group.username)}`;
    document.getElementById("story-time").textContent = relTime(story.created_at);
    document.getElementById("story-pause-btn").innerHTML = storyPaused ? IC.play : IC.pause;
    document.getElementById("story-mute-btn").innerHTML = storyMuted ? IC.volOff : IC.volOn;
    const likeBtn = document.getElementById("story-like-btn");
    likeBtn.classList.remove("liked");
    likeBtn.innerHTML = IC.heart;

    renderStoryPeek(document.getElementById("story-peek-prev"), activeGroupIdx - 1);
    renderStoryPeek(document.getElementById("story-peek-next"), activeGroupIdx + 1);

    const bars = document.getElementById("story-progress-bars");
    bars.innerHTML = group.stories
      .map((_, i) => `<div class="story-bar"><span style="width:${i < activeStoryIdx ? 100 : 0}%"></span></div>`)
      .join("");

    const video = document.getElementById("story-video");
    video.src = story.media_url;
    video.muted = storyMuted;
    video.currentTime = 0;
    if (!storyPaused) video.play().catch(() => {});

    video.ontimeupdate = () => {
      const span = bars.children[activeStoryIdx]?.firstElementChild;
      if (span && video.duration) {
        span.style.width = `${Math.min(100, (video.currentTime / video.duration) * 100)}%`;
      }
    };
    video.onended = () => stepStory(1);

    if (me()) {
      try {
        await api(`/api/stories/${story.id}/view`, { method: "POST" });
        story.viewed = true;
        group.all_viewed = group.stories.every((s) => s.viewed);
        document.querySelectorAll(`[data-story-ring="${group.user_id}"]`).forEach((ring) => {
          if (group.all_viewed) ring.classList.add("viewed");
        });
      } catch (_) {}
    }
  }

  function stepStory(dir) {
    const group = storyGroups[activeGroupIdx];
    if (!group) return closeStory();
    let nextStory = activeStoryIdx + dir;
    if (nextStory >= group.stories.length) {
      if (activeGroupIdx + 1 < storyGroups.length) {
        activeGroupIdx += 1;
        activeStoryIdx = 0;
      } else {
        return closeStory();
      }
    } else if (nextStory < 0) {
      if (activeGroupIdx > 0) {
        activeGroupIdx -= 1;
        activeStoryIdx = storyGroups[activeGroupIdx].stories.length - 1;
      } else {
        activeStoryIdx = 0;
      }
    } else {
      activeStoryIdx = nextStory;
    }
    showActiveStory();
  }

  function closeStory() {
    const video = document.getElementById("story-video");
    if (video) { video.pause(); video.removeAttribute("src"); }
    document.getElementById("story-modal")?.classList.add("hidden");
  }

  function bindStoryControls() {
    document.querySelectorAll("[data-close-story]").forEach((el) => el.addEventListener("click", closeStory));
    document.getElementById("story-prev")?.addEventListener("click", () => stepStory(-1));
    document.getElementById("story-next")?.addEventListener("click", () => stepStory(1));
    document.getElementById("story-tap-prev")?.addEventListener("click", () => stepStory(-1));
    document.getElementById("story-tap-next")?.addEventListener("click", () => stepStory(1));

    const pauseBtn = document.getElementById("story-pause-btn");
    if (pauseBtn) {
      pauseBtn.innerHTML = IC.pause;
      pauseBtn.addEventListener("click", () => {
        const video = document.getElementById("story-video");
        storyPaused = !storyPaused;
        if (storyPaused) video.pause();
        else video.play().catch(() => {});
        pauseBtn.innerHTML = storyPaused ? IC.play : IC.pause;
      });
    }
    document.getElementById("story-mute-btn")?.addEventListener("click", () => {
      const video = document.getElementById("story-video");
      storyMuted = !storyMuted;
      video.muted = storyMuted;
      document.getElementById("story-mute-btn").innerHTML = storyMuted ? IC.volOff : IC.volOn;
    });
    document.getElementById("story-like-btn")?.addEventListener("click", (e) => {
      const b = e.currentTarget;
      const liked = b.classList.toggle("liked");
      b.innerHTML = liked ? IC.heartFill : IC.heart;
      if (liked) toast("Reaction sent");
    });
    document.getElementById("story-reply-form")?.addEventListener("submit", (e) => {
      e.preventDefault();
      const inp = document.getElementById("story-reply-input");
      if (!inp.value.trim()) return;
      toast("Reply sent (demo)");
      inp.value = "";
    });
  }

  // --- Shared Social Actions ---
  async function setLikeState(postId, shouldLike, btn, countEl, shortFmt = false) {
    if (!me()) {
      window.location.href = "/login";
      return;
    }
    try {
      const res = await api(`/api/posts/${postId}/like`, { method: shouldLike ? "POST" : "DELETE" });
      if (btn) {
        btn.classList.toggle("liked", res.liked);
        const target = btn.querySelector("[data-like-ic]") || btn;
        target.innerHTML = res.liked ? IC.heartFill : IC.heart;
      }
      if (countEl) {
        countEl.textContent = shortFmt
          ? String(res.likes_count)
          : `${res.likes_count} ${res.likes_count === 1 ? "like" : "likes"}`;
      }
    } catch (e) {
      toast(e.message);
    }
  }

  async function toggleFollow(username, btn, onDone, labels = { on: "Following", off: "Follow" }) {
    if (!me()) {
      window.location.href = "/login";
      return;
    }
    const following = btn.classList.contains("following");
    try {
      const res = await api(`/api/users/${encodeURIComponent(username)}/follow`, {
        method: following ? "DELETE" : "POST",
      });
      btn.classList.toggle("following", res.following);
      btn.textContent = res.following ? labels.on : labels.off;
      if (onDone) onDone(res);
    } catch (e) {
      toast(e.message);
    }
  }

  // --- Page: Home Feed ---
  async function initFeedPage() {
    const strip = document.getElementById("stories-strip");
    const feedList = document.getElementById("feed-list");
    const railAcct = document.getElementById("rail-account");
    const railSug = document.getElementById("suggested-rail");

    if (me()) {
      railAcct.innerHTML = `
        <div class="user-row">
          <a href="/u/${esc(me().username)}"><img src="${esc(me().avatar_url)}" class="avatar-sm" alt=""></a>
          <div class="user-row-info">
            <a href="/u/${esc(me().username)}" class="user-row-name">${esc(me().username)}${verifiedBadge(me().username)}</a>
            <span class="user-row-sub">Active session</span>
          </div>
          <a href="/upload" class="btn-text-accent">Create</a>
        </div>`;
    } else {
      railAcct.innerHTML = `
        <div style="display:flex;flex-direction:column;gap:10px">
          <span class="muted small">Log in to like, comment, and post videos.</span>
          <div style="display:flex;gap:8px">
            <a href="/login" class="btn-solid btn-sm" style="flex:1">Log in</a>
            <a href="/signup" class="btn-surface btn-sm" style="flex:1">Sign up</a>
          </div>
        </div>`;
    }

    const storyAuthors = new Set();
    try {
      const sdata = await api("/api/stories");
      storyGroups = sdata.story_groups || [];
      storyGroups.forEach((g) => storyAuthors.add(g.user_id));
      if (!storyGroups.length) {
        strip.innerHTML = `<span class="muted small">No active stories</span>`;
      } else {
        strip.innerHTML = storyGroups
          .map(
            (g, idx) => `
          <button type="button" class="story-bubble" data-open-story="${idx}">
            <span class="story-ring ${g.all_viewed ? "viewed" : ""}" data-story-ring="${g.user_id}">
              <img src="${esc(g.avatar_url)}" alt="${esc(g.username)}">
            </span>
            <span class="story-name">${esc(g.username)}</span>
          </button>`
          )
          .join("");
        strip.querySelectorAll("[data-open-story]").forEach((btn) =>
          btn.addEventListener("click", () => openStoryGroup(Number(btn.dataset.openStory)))
        );
      }
    } catch (e) {
      strip.innerHTML = `<div class="alert-error">${esc(e.message)}</div>`;
    }

    try {
      const edata = await api("/api/explore");
      const users = (edata.suggested_users || []).slice(0, 5);
      railSug.innerHTML = users
        .map(
          (u) => `
        <div class="user-row">
          <a href="/u/${esc(u.username)}"><img src="${esc(u.avatar_url)}" class="avatar-xs" alt=""></a>
          <div class="user-row-info">
            <a href="/u/${esc(u.username)}" class="user-row-name">${esc(u.username)}${verifiedBadge(u.username)}</a>
            <span class="user-row-sub">${fmtFollowers(u.followers_count)}</span>
          </div>
          <button type="button" class="btn-text-accent ${u.is_following ? "following" : ""}" data-follow-user="${esc(u.username)}">${u.is_following ? "Following" : "Follow"}</button>
        </div>`
        )
        .join("");
      railSug.querySelectorAll("[data-follow-user]").forEach((btn) =>
        btn.addEventListener("click", () => toggleFollow(btn.dataset.followUser, btn))
      );
    } catch (_) {}

    const savedSet = getSavedSet();
    try {
      const fdata = await api("/api/feed");
      const posts = fdata.posts || [];
      if (!posts.length) {
        feedList.innerHTML = `<div class="loading-pill">No posts yet. <a href="/upload" class="btn-text-accent">Share the first video</a></div>`;
        return;
      }
      const postsById = new Map(posts.map((p) => [p.id, p]));
      feedList.innerHTML = posts
        .map((p) => {
          const isSaved = savedSet.has(p.id);
          const isOwn = me()?.username === p.username;
          const hasStory = storyAuthors.has(p.user_id);
          return `
        <article class="post-card" data-post-id="${p.id}">
          <header class="post-header">
            <div class="post-author-row">
              <a href="/u/${esc(p.username)}" class="avatar-ring-sm ${hasStory ? "" : "plain"}">
                <img src="${esc(p.avatar_url)}" alt="${esc(p.username)}">
              </a>
              <div class="post-author-meta">
                <a href="/u/${esc(p.username)}" class="post-username">${esc(p.username)}${verifiedBadge(p.username)}</a>
                <span class="post-dot">·</span>
                <span class="post-time-inline">${relTime(p.created_at)}</span>
                ${
                  !isOwn && !p.followed_by_me
                    ? `<span class="post-dot">·</span><button type="button" class="post-header-follow" data-header-follow="${esc(p.username)}">Follow</button>`
                    : ""
                }
              </div>
            </div>
            <button type="button" class="icon-btn" data-open-options="${p.id}" aria-label="More options">${IC.more}</button>
          </header>

          <div class="post-media-wrap" data-media-post="${p.id}">
            <video src="${esc(p.video_url)}" ${posterAttr(p.video_url)} playsinline muted loop preload="metadata"></video>
            ${p.is_reel ? `<span class="media-reel-tag" aria-label="Reel">${IC.reelBadge}</span>` : ""}
            <button type="button" class="media-corner-btn" data-mute-btn aria-label="Toggle sound">${IC.volOff}</button>
          </div>

          <div class="post-actions">
            <div class="post-actions-left">
              <button type="button" class="action-ic-btn ${p.liked_by_me ? "liked" : ""}" data-like-btn="${p.id}" aria-label="Like">${p.liked_by_me ? IC.heartFill : IC.heart}</button>
              <button type="button" class="action-ic-btn" data-open-comments="${p.id}" aria-label="Comment">${IC.comment}</button>
              <button type="button" class="action-ic-btn" data-share-post="${p.id}" aria-label="Share">${IC.share}</button>
            </div>
            <button type="button" class="action-ic-btn" data-save-post="${p.id}" aria-label="${isSaved ? "Unsave" : "Save"}">${isSaved ? IC.bookmarkFill : IC.bookmark}</button>
          </div>

          <div class="post-body">
            <div class="post-likes" id="likes-count-${p.id}">${p.likes_count} ${p.likes_count === 1 ? "like" : "likes"}</div>
            <p class="post-caption"><a href="/u/${esc(p.username)}"><strong>${esc(p.username)}</strong></a>${esc(p.caption)}</p>
            ${
              p.comments_count > 0
                ? `<button type="button" class="post-comments-link" data-open-comments="${p.id}" id="comments-toggle-${p.id}">View all ${p.comments_count} comments</button>`
                : `<button type="button" class="post-comments-link hidden" data-open-comments="${p.id}" id="comments-toggle-${p.id}"></button>`
            }
            <div class="comments-preview" id="comments-preview-${p.id}"></div>
          </div>

          <form class="inline-comment-form" data-inline-comment="${p.id}">
            <input type="text" placeholder="Add a comment..." maxlength="400" required>
            <button type="submit" class="btn-text-accent" disabled>Post</button>
          </form>
        </article>`;
        })
        .join("");

      const io = new IntersectionObserver(
        (entries) => {
          entries.forEach((en) => {
            if (en.isIntersecting) en.target.play().catch(() => {});
            else en.target.pause();
          });
        },
        { threshold: 0.55 }
      );

      feedList.querySelectorAll(".post-media-wrap").forEach((wrap) => {
        const video = wrap.querySelector("video");
        const postId = Number(wrap.dataset.mediaPost);
        io.observe(video);

        let lastTap = 0;
        let singleTimer = null;
        wrap.addEventListener("click", (e) => {
          if (e.target.closest("[data-mute-btn]")) return;
          const now = Date.now();
          if (now - lastTap < 280) {
            clearTimeout(singleTimer);
            triggerHeartBurst(wrap);
            const btn = document.querySelector(`[data-like-btn="${postId}"]`);
            setLikeState(postId, true, btn, document.getElementById(`likes-count-${postId}`));
          } else {
            singleTimer = setTimeout(() => {
              if (video.paused) video.play().catch(() => {});
              else video.pause();
            }, 220);
          }
          lastTap = now;
        });

        const mute = wrap.querySelector("[data-mute-btn]");
        mute.addEventListener("click", (e) => {
          e.stopPropagation();
          video.muted = !video.muted;
          mute.innerHTML = video.muted ? IC.volOff : IC.volOn;
        });
      });

      feedList.querySelectorAll("[data-like-btn]").forEach((btn) => {
        const id = Number(btn.dataset.likeBtn);
        btn.addEventListener("click", () => {
          const liked = btn.classList.contains("liked");
          setLikeState(id, !liked, btn, document.getElementById(`likes-count-${id}`));
        });
      });
      feedList.querySelectorAll("[data-save-post]").forEach((btn) => {
        btn.addEventListener("click", () => toggleSaved(Number(btn.dataset.savePost), btn));
      });
      feedList.querySelectorAll("[data-share-post]").forEach((btn) => {
        btn.addEventListener("click", () => copyPostLink(Number(btn.dataset.sharePost)));
      });
      feedList.querySelectorAll("[data-open-options]").forEach((btn) => {
        btn.addEventListener("click", () => openOptionsModal(postsById.get(Number(btn.dataset.openOptions))));
      });
      feedList.querySelectorAll("[data-header-follow]").forEach((btn) => {
        btn.addEventListener("click", () => toggleFollow(btn.dataset.headerFollow, btn));
      });
      feedList.querySelectorAll("[data-open-comments]").forEach((btn) => {
        const id = Number(btn.dataset.openComments);
        btn.addEventListener("click", () =>
          openCommentsModal(id, (count) => {
            const t = document.getElementById(`comments-toggle-${id}`);
            if (t) {
              t.classList.remove("hidden");
              t.textContent = `View all ${count} comments`;
            }
          })
        );
      });
      feedList.querySelectorAll("[data-inline-comment]").forEach((form) => {
        bindCommentSubmitEnable(form);
        const id = Number(form.dataset.inlineComment);
        form.addEventListener("submit", async (e) => {
          e.preventDefault();
          const input = form.querySelector("input");
          const body = input.value.trim();
          if (!body) return;
          try {
            const res = await api(`/api/posts/${id}/comments`, { method: "POST", json: { body } });
            input.value = "";
            form.querySelector("button[type='submit']").disabled = true;
            const preview = document.getElementById(`comments-preview-${id}`);
            const line = document.createElement("div");
            line.className = "comment-line";
            line.innerHTML = `<strong>${esc(res.comment.username)}</strong>${esc(res.comment.body)}`;
            preview.appendChild(line);
            const t = document.getElementById(`comments-toggle-${id}`);
            if (t) {
              t.classList.remove("hidden");
              t.textContent = `View all ${res.comments_count} comments`;
            }
          } catch (err) {
            toast(err.message);
          }
        });
      });
    } catch (e) {
      feedList.innerHTML = `<div class="alert-error">${esc(e.message)}</div>`;
    }
  }

  // --- Page: Reels ---
  async function initReelsPage() {
    const vp = document.getElementById("reels-viewport");
    const savedSet = getSavedSet();
    let globalMuted = true;

    try {
      const data = await api("/api/reels");
      const reels = data.reels || [];
      if (!reels.length) {
        vp.innerHTML = `<div class="loading-pill">No reels yet</div>`;
        return;
      }
      const byId = new Map(reels.map((r) => [r.id, r]));

      vp.innerHTML = reels
        .map((r) => {
          const isSaved = savedSet.has(r.id);
          const isOwn = me()?.username === r.username;
          return `
        <section class="reel-slide" data-reel-id="${r.id}">
          <div class="reel-stage-inner">
            <div class="reel-frame" data-reel-frame="${r.id}">
              <video src="${esc(r.video_url)}" ${posterAttr(r.video_url)} playsinline muted loop preload="metadata"></video>
              <button type="button" class="reel-mute-pill" data-reel-mute aria-label="Toggle sound">${IC.volOff}</button>
              <div class="reel-paused-icon hidden"><div class="reel-paused-circle">${IC.play}</div></div>
              <div class="reel-overlay-bottom">
                <div class="reel-user">
                  <a href="/u/${esc(r.username)}" class="reel-user-link">
                    <img src="${esc(r.avatar_url)}" class="avatar-xs" alt="">
                    <span>${esc(r.username)}${verifiedBadge(r.username)}</span>
                  </a>
                  ${
                    isOwn
                      ? ""
                      : `<button type="button" class="reel-follow-outline ${r.followed_by_me ? "following" : ""}" data-follow-user="${esc(r.username)}">${r.followed_by_me ? "Following" : "Follow"}</button>`
                  }
                </div>
                <p class="reel-caption">${esc(r.caption)}</p>
                <div class="reel-audio-row">${IC.music}<span>Original audio · ${esc(r.username)}</span></div>
              </div>
              <div class="reel-progress"><span></span></div>
            </div>
            <div class="reel-side-actions">
              <button type="button" class="reel-ctrl ${r.liked_by_me ? "liked" : ""}" data-reel-like="${r.id}" aria-label="Like">
                <span data-like-ic>${r.liked_by_me ? IC.heartFill : IC.heart}</span>
                <span id="reel-likes-${r.id}">${r.likes_count}</span>
              </button>
              <button type="button" class="reel-ctrl" data-reel-comments="${r.id}" aria-label="Comments">
                ${IC.comment}
                <span id="reel-comments-${r.id}">${r.comments_count}</span>
              </button>
              <button type="button" class="reel-ctrl" data-reel-share="${r.id}" aria-label="Share">
                ${IC.share}
              </button>
              <button type="button" class="reel-ctrl" data-reel-save="${r.id}" aria-label="Save">
                ${isSaved ? IC.bookmarkFill : IC.bookmark}
              </button>
              <button type="button" class="reel-ctrl" data-reel-more="${r.id}" aria-label="More">
                ${IC.more}
              </button>
              <a href="/u/${esc(r.username)}" class="reel-disc" aria-label="${esc(r.username)}">
                <img src="${esc(r.avatar_url)}" alt="">
              </a>
            </div>
          </div>
        </section>`;
        })
        .join("");

      const io = new IntersectionObserver(
        (entries) => {
          entries.forEach((en) => {
            const video = en.target.querySelector("video");
            const paused = en.target.querySelector(".reel-paused-icon");
            if (en.isIntersecting) {
              video.muted = globalMuted;
              en.target.querySelector("[data-reel-mute]").innerHTML = globalMuted ? IC.volOff : IC.volOn;
              paused.classList.add("hidden");
              video.play().catch(() => {});
            } else {
              video.pause();
            }
          });
        },
        { root: vp, threshold: 0.65 }
      );

      vp.querySelectorAll(".reel-slide").forEach((slide) => {
        io.observe(slide);
        const frame = slide.querySelector(".reel-frame");
        const video = slide.querySelector("video");
        const pausedIcon = slide.querySelector(".reel-paused-icon");
        const barSpan = slide.querySelector(".reel-progress > span");
        const id = Number(frame.dataset.reelFrame);

        video.addEventListener("timeupdate", () => {
          if (video.duration) barSpan.style.width = `${(video.currentTime / video.duration) * 100}%`;
        });

        let lastTap = 0;
        let singleTimer = null;
        frame.addEventListener("click", (e) => {
          if (e.target.closest("button, a")) return;
          const now = Date.now();
          if (now - lastTap < 280) {
            clearTimeout(singleTimer);
            triggerHeartBurst(frame);
            const btn = slide.querySelector(`[data-reel-like="${id}"]`);
            setLikeState(id, true, btn, document.getElementById(`reel-likes-${id}`), true);
          } else {
            singleTimer = setTimeout(() => {
              if (video.paused) {
                video.play().catch(() => {});
                pausedIcon.classList.add("hidden");
              } else {
                video.pause();
                pausedIcon.classList.remove("hidden");
              }
            }, 220);
          }
          lastTap = now;
        });

        slide.querySelector("[data-reel-mute]").addEventListener("click", () => {
          globalMuted = !globalMuted;
          video.muted = globalMuted;
          vp.querySelectorAll("[data-reel-mute]").forEach((m) => (m.innerHTML = globalMuted ? IC.volOff : IC.volOn));
        });
      });

      vp.querySelectorAll("[data-reel-like]").forEach((btn) => {
        const id = Number(btn.dataset.reelLike);
        btn.addEventListener("click", () => {
          const liked = btn.classList.contains("liked");
          setLikeState(id, !liked, btn, document.getElementById(`reel-likes-${id}`), true);
        });
      });
      vp.querySelectorAll("[data-reel-comments]").forEach((btn) => {
        const id = Number(btn.dataset.reelComments);
        btn.addEventListener("click", () =>
          openCommentsModal(id, (count) => {
            document.getElementById(`reel-comments-${id}`).textContent = String(count);
          })
        );
      });
      vp.querySelectorAll("[data-reel-share]").forEach((btn) =>
        btn.addEventListener("click", () => copyPostLink(Number(btn.dataset.reelShare)))
      );
      vp.querySelectorAll("[data-reel-save]").forEach((btn) =>
        btn.addEventListener("click", () => toggleSaved(Number(btn.dataset.reelSave), btn))
      );
      vp.querySelectorAll("[data-reel-more]").forEach((btn) =>
        btn.addEventListener("click", () => openOptionsModal(byId.get(Number(btn.dataset.reelMore))))
      );
      vp.querySelectorAll("[data-follow-user]").forEach((btn) =>
        btn.addEventListener("click", () => toggleFollow(btn.dataset.followUser, btn))
      );
    } catch (e) {
      vp.innerHTML = `<div class="alert-error">${esc(e.message)}</div>`;
    }
  }

  // --- Shared Grid Tile ---
  function renderGridTile(p) {
    return `
      <a href="/posts/${p.id}" class="grid-tile">
        <video src="${esc(p.video_url)}" ${posterAttr(p.video_url)} muted loop playsinline preload="metadata"></video>
        ${p.is_reel ? `<span class="grid-reel-icon">${IC.reelBadge}</span>` : ""}
        <div class="grid-overlay">
          <span class="grid-overlay-stat">${IC.heartFill} ${p.likes_count}</span>
          <span class="grid-overlay-stat">${IC.commentFill} ${p.comments_count}</span>
        </div>
      </a>`;
  }

  function bindGridHoverPlay(container) {
    container.querySelectorAll(".grid-tile").forEach((tile) => {
      const v = tile.querySelector("video");
      if (!v) return;
      tile.addEventListener("mouseenter", () => v.play().catch(() => {}));
      tile.addEventListener("mouseleave", () => v.pause());
    });
  }

  // --- Page: Explore & Search ---
  async function initExplorePage() {
    const input = document.getElementById("search-input");
    const clearBtn = document.getElementById("search-clear");
    const results = document.getElementById("search-results");
    const sugGrid = document.getElementById("suggested-grid");
    const grid = document.getElementById("explore-grid");

    try {
      const data = await api("/api/explore");
      sugGrid.innerHTML = (data.suggested_users || [])
        .map(
          (u) => `
        <div class="creator-card">
          <a href="/u/${esc(u.username)}"><img src="${esc(u.avatar_url)}" class="avatar-sm" alt=""></a>
          <a href="/u/${esc(u.username)}" class="user-row-name">${esc(u.username)}${verifiedBadge(u.username)}</a>
          <span class="muted tiny tabular">${fmtFollowers(u.followers_count)}</span>
          <button type="button" class="btn-follow btn-sm ${u.is_following ? "following" : ""}" data-follow-user="${esc(u.username)}">${u.is_following ? "Following" : "Follow"}</button>
        </div>`
        )
        .join("");
      sugGrid.querySelectorAll("[data-follow-user]").forEach((btn) =>
        btn.addEventListener("click", () => toggleFollow(btn.dataset.followUser, btn))
      );

      grid.innerHTML = (data.posts || []).map(renderGridTile).join("");
      bindGridHoverPlay(grid);
    } catch (e) {
      grid.innerHTML = `<div class="alert-error">${esc(e.message)}</div>`;
    }

    if (window.location.hash === "#search") input.focus();

    let timer;
    clearBtn.addEventListener("click", () => {
      input.value = "";
      clearBtn.classList.add("hidden");
      results.classList.add("hidden");
      results.innerHTML = "";
      input.focus();
    });

    input.addEventListener("input", () => {
      clearTimeout(timer);
      const q = input.value.trim();
      clearBtn.classList.toggle("hidden", !q);
      if (!q) {
        results.classList.add("hidden");
        results.innerHTML = "";
        return;
      }
      timer = setTimeout(async () => {
        try {
          const s = await api(`/api/search?q=${encodeURIComponent(q)}`);
          results.classList.remove("hidden");
          if (!s.users.length) {
            results.innerHTML = `<p class="muted small" style="margin:6px;text-align:center">No results found for "${esc(q)}"</p>`;
            return;
          }
          results.innerHTML = s.users
            .map(
              (u) => `
            <div class="user-row">
              <a href="/u/${esc(u.username)}"><img src="${esc(u.avatar_url)}" class="avatar-sm" alt=""></a>
              <div class="user-row-info">
                <a href="/u/${esc(u.username)}" class="user-row-name">${esc(u.username)}${verifiedBadge(u.username)}</a>
                <span class="user-row-sub">${esc(u.bio || fmtFollowers(u.followers_count))}</span>
              </div>
              <button type="button" class="btn-follow btn-sm ${u.is_following ? "following" : ""}" data-follow-user="${esc(u.username)}">${u.is_following ? "Following" : "Follow"}</button>
            </div>`
            )
            .join("");
          results.querySelectorAll("[data-follow-user]").forEach((btn) =>
            btn.addEventListener("click", () => toggleFollow(btn.dataset.followUser, btn))
          );
        } catch (err) {
          toast(err.message);
        }
      }, 160);
    });
  }

  // --- Page: Profile ---
  async function initProfilePage() {
    const root = document.getElementById("profile-root");
    const username = root.dataset.profileUsername;
    let selectedAvatar = "/static/avatars/default.svg";
    let activeTab = "posts";
    let profileData = null;

    async function renderTabGrid() {
      const container = document.getElementById("profile-tab-content");
      if (!container || !profileData) return;

      let list = [];
      if (activeTab === "posts") list = profileData.posts;
      else if (activeTab === "reels") list = profileData.posts.filter((p) => p.is_reel);
      else if (activeTab === "saved") {
        const savedIds = getSavedSet();
        if (!savedIds.size) {
          container.innerHTML = `<div class="loading-pill">No saved posts yet</div>`;
          return;
        }
        try {
          const all = await api("/api/explore");
          list = (all.posts || []).filter((p) => savedIds.has(p.id));
        } catch (_) {}
      }

      if (!list.length) {
        container.innerHTML = `<div class="loading-pill">No ${activeTab} yet</div>`;
        return;
      }
      container.innerHTML = `<div class="ig-grid">${list.map(renderGridTile).join("")}</div>`;
      bindGridHoverPlay(container);
    }

    async function render() {
      try {
        const d = await api(`/api/users/${encodeURIComponent(username)}`);
        profileData = d;
        const u = d.user;
        selectedAvatar = u.avatar_url;
        const hasPosts = d.posts.length > 0;

        root.innerHTML = `
          <header class="profile-header">
            <div class="profile-avatar-ring ${hasPosts ? "" : "plain"}">
              <img src="${esc(u.avatar_url)}" alt="${esc(u.username)}">
            </div>
            <div class="profile-meta">
              <div class="profile-top">
                <h1>${esc(u.username)}${verifiedBadge(u.username)}</h1>
                ${
                  d.is_self
                    ? `<button type="button" class="btn-surface" id="open-edit-profile">Edit profile</button>
                       <a href="/upload" class="btn-surface">New post</a>`
                    : `<button type="button" class="btn-follow ${d.is_following ? "following" : ""}" id="profile-follow-btn">${d.is_following ? "Following" : "Follow"}</button>`
                }
              </div>
              <div class="profile-stats">
                <span><strong>${d.posts_count}</strong> posts</span>
                <span><strong id="profile-followers-count">${d.followers_count}</strong> followers</span>
                <span><strong>${d.following_count}</strong> following</span>
              </div>
              <p class="profile-bio">${esc(u.bio || "")}</p>
            </div>
          </header>

          ${
            hasPosts
              ? `<div class="profile-highlights">${d.posts
                  .slice(0, 4)
                  .map(
                    (p, i) => `
                  <a href="/posts/${p.id}" class="highlight-item">
                    <div class="highlight-circle"><video src="${esc(p.video_url)}" ${posterAttr(p.video_url)} muted playsinline preload="metadata"></video></div>
                    <span class="highlight-label">${i === 0 ? "Latest" : `Clip ${i + 1}`}</span>
                  </a>`
                  )
                  .join("")}</div>`
              : ""
          }

          <div class="profile-tabs" role="tablist">
            <button type="button" class="profile-tab active" data-tab="posts">${IC.grid}<span>POSTS</span></button>
            <button type="button" class="profile-tab" data-tab="reels">${IC.reelBadge}<span>REELS</span></button>
            ${d.is_self ? `<button type="button" class="profile-tab" data-tab="saved">${IC.bookmark}<span>SAVED</span></button>` : ""}
          </div>
          <div id="profile-tab-content"></div>`;

        document.getElementById("profile-follow-btn")?.addEventListener("click", (e) =>
          toggleFollow(u.username, e.currentTarget, (res) => {
            document.getElementById("profile-followers-count").textContent = String(res.followers_count);
          })
        );
        document.getElementById("open-edit-profile")?.addEventListener("click", () => {
          document.getElementById("edit-bio").value = u.bio || "";
          document.querySelectorAll("#avatar-picker button").forEach((b) =>
            b.classList.toggle("selected", b.dataset.avatar === selectedAvatar)
          );
          document.getElementById("edit-profile-modal").classList.remove("hidden");
        });
        root.querySelectorAll("[data-tab]").forEach((btn) =>
          btn.addEventListener("click", () => {
            activeTab = btn.dataset.tab;
            root.querySelectorAll("[data-tab]").forEach((x) => x.classList.toggle("active", x === btn));
            renderTabGrid();
          })
        );
        renderTabGrid();
      } catch (e) {
        root.innerHTML = `<div class="alert-error">${esc(e.message)}</div>`;
      }
    }

    document.querySelectorAll("[data-close-edit-profile]").forEach((el) =>
      el.addEventListener("click", () => document.getElementById("edit-profile-modal").classList.add("hidden"))
    );
    document.querySelectorAll("#avatar-picker button").forEach((b) =>
      b.addEventListener("click", () => {
        selectedAvatar = b.dataset.avatar;
        document.querySelectorAll("#avatar-picker button").forEach((x) => x.classList.toggle("selected", x === b));
      })
    );
    document.getElementById("edit-profile-form")?.addEventListener("submit", async (e) => {
      e.preventDefault();
      try {
        await api("/api/me", {
          method: "PATCH",
          json: { bio: document.getElementById("edit-bio").value, avatar_url: selectedAvatar },
        });
        document.getElementById("edit-profile-modal").classList.add("hidden");
        toast("Profile updated");
        render();
      } catch (err) {
        toast(err.message);
      }
    });

    render();
  }

  // --- Page: Post Detail ---
  async function initPostDetailPage() {
    const root = document.getElementById("post-detail-root");
    const postId = Number(root.dataset.postId);
    const saved = getSavedSet().has(postId);

    try {
      const d = await api(`/api/posts/${postId}`);
      const p = d.post;
      root.innerHTML = `
        <div class="post-detail-grid">
          <div class="post-detail-video">
            <video src="${esc(p.video_url)}" controls autoplay muted loop playsinline></video>
          </div>
          <div class="post-detail-side">
            <div class="post-detail-head">
              <a href="/u/${esc(p.username)}" class="user-row" style="gap:10px">
                <img src="${esc(p.avatar_url)}" class="avatar-xs" alt="">
                <span class="post-username">${esc(p.username)}${verifiedBadge(p.username)}</span>
              </a>
              <span class="muted tiny">${relTime(p.created_at)}</span>
            </div>
            <div class="comments-scroll" id="detail-comments"></div>
            <div class="post-detail-foot">
              <div class="post-actions" style="padding:4px 0 6px">
                <div class="post-actions-left">
                  <button type="button" class="action-ic-btn ${p.liked_by_me ? "liked" : ""}" id="detail-like" aria-label="Like">${p.liked_by_me ? IC.heartFill : IC.heart}</button>
                  <button type="button" class="action-ic-btn" id="detail-share" aria-label="Share">${IC.share}</button>
                </div>
                <button type="button" class="action-ic-btn" id="detail-save" aria-label="Save">${saved ? IC.bookmarkFill : IC.bookmark}</button>
              </div>
              <div class="post-likes" id="detail-likes-count">${p.likes_count} ${p.likes_count === 1 ? "like" : "likes"}</div>
            </div>
            <form class="comment-form" id="detail-comment-form">
              <input type="text" placeholder="Add a comment..." maxlength="400" required>
              <button type="submit" class="btn-text-accent" disabled>Post</button>
            </form>
          </div>
        </div>`;

      const list = document.getElementById("detail-comments");
      renderCommentsInto(list, d.comments);
      if (p.caption) {
        const cap = document.createElement("div");
        cap.className = "user-row";
        cap.style.alignItems = "flex-start";
        cap.innerHTML = `<img src="${esc(p.avatar_url)}" class="avatar-xs" alt=""><div class="comment-line"><strong>${esc(p.username)}${verifiedBadge(p.username)}</strong>${esc(p.caption)}</div>`;
        list.prepend(cap);
      }

      document.getElementById("detail-like").addEventListener("click", (e) => {
        const b = e.currentTarget;
        setLikeState(postId, !b.classList.contains("liked"), b, document.getElementById("detail-likes-count"));
      });
      document.getElementById("detail-share").addEventListener("click", () => copyPostLink(postId));
      document.getElementById("detail-save").addEventListener("click", (e) => toggleSaved(postId, e.currentTarget));

      const form = document.getElementById("detail-comment-form");
      bindCommentSubmitEnable(form);
      form.addEventListener("submit", async (e) => {
        e.preventDefault();
        const input = form.querySelector("input");
        const body = input.value.trim();
        if (!body) return;
        try {
          await api(`/api/posts/${postId}/comments`, { method: "POST", json: { body } });
          input.value = "";
          form.querySelector("button[type='submit']").disabled = true;
          const refreshed = await api(`/api/posts/${postId}/comments`);
          renderCommentsInto(list, refreshed.comments);
        } catch (err) {
          toast(err.message);
        }
      });
    } catch (e) {
      root.innerHTML = `<div class="alert-error">${esc(e.message)}</div>`;
    }
  }

  // --- Page: Upload ---
  function initUploadPage() {
    const fileInput = document.getElementById("video-file");
    const preview = document.getElementById("upload-preview");
    const placeholder = document.getElementById("dropzone-placeholder");
    const caption = document.getElementById("upload-caption");
    const counter = document.getElementById("caption-counter");
    const form = document.getElementById("upload-form");
    const errBox = document.getElementById("upload-error");
    const submitBtn = document.getElementById("upload-submit");

    caption.addEventListener("input", () => {
      counter.textContent = `${caption.value.length}/500`;
    });

    fileInput.addEventListener("change", () => {
      const f = fileInput.files[0];
      errBox.classList.add("hidden");
      if (!f) return;
      if (f.size > 25 * 1024 * 1024) {
        errBox.textContent = "Video is larger than 25 MB.";
        errBox.classList.remove("hidden");
        fileInput.value = "";
        return;
      }
      preview.src = URL.createObjectURL(f);
      preview.classList.remove("hidden");
      placeholder.classList.add("hidden");
    });

    form.addEventListener("submit", async (e) => {
      e.preventDefault();
      errBox.classList.add("hidden");
      const f = fileInput.files[0];
      if (!f) {
        errBox.textContent = "Select a video file first.";
        errBox.classList.remove("hidden");
        return;
      }
      const fd = new FormData();
      fd.append("video", f);
      fd.append("caption", caption.value);
      fd.append("is_reel", document.getElementById("upload-is-reel").checked ? "true" : "false");

      submitBtn.disabled = true;
      submitBtn.textContent = "Sharing";
      try {
        const res = await api("/api/posts", { method: "POST", body: fd });
        window.location.href = `/posts/${res.post.id}`;
      } catch (err) {
        errBox.textContent = err.message;
        errBox.classList.remove("hidden");
        submitBtn.disabled = false;
        submitBtn.textContent = "Share";
      }
    });
  }

  // --- Page: Notifications ---
  async function initNotificationsPage() {
    const list = document.getElementById("notifications-list");
    const btn = document.getElementById("mark-read-btn");

    async function load() {
      try {
        const [d, ed] = await Promise.all([api("/api/notifications"), api("/api/explore")]);
        updateUnreadBadges(d.unread_count || 0);
        if (!d.notifications.length) {
          list.innerHTML = `<div class="loading-pill">No activity yet</div>`;
          return;
        }
        const postMap = new Map((ed.posts || []).map((p) => [p.id, p]));
        const today = [];
        const earlier = [];
        const now = Date.now();
        d.notifications.forEach((n) => {
          if (now - new Date(n.created_at).getTime() < 86400000) today.push(n);
          else earlier.push(n);
        });

        const renderRows = (rows) =>
          rows
            .map((n) => {
              let text = "started following you";
              if (n.type === "like") text = "liked your video";
              else if (n.type === "comment") text = `commented: "${esc(n.comment_preview || "")}"`;
              const href = n.post_id ? `/posts/${n.post_id}` : `/u/${esc(n.actor_username)}`;
              const p = n.post_id ? postMap.get(n.post_id) : null;
              const trailing =
                n.type === "follow"
                  ? `<button type="button" class="btn-follow btn-sm" data-notif-follow="${esc(n.actor_username)}">Follow</button>`
                  : p
                  ? `<a href="${href}" class="notif-thumb"><video src="${esc(p.video_url)}" ${posterAttr(p.video_url)} muted playsinline preload="metadata"></video></a>`
                  : "";
              return `
                <div class="notif-row ${n.read_at ? "" : "unread"}">
                  <a href="/u/${esc(n.actor_username)}"><img src="${esc(n.actor_avatar_url)}" class="avatar-sm" alt=""></a>
                  <a href="${href}" class="notif-text"><strong>${esc(n.actor_username)}</strong> ${text} <span class="muted tiny">${relTime(n.created_at)}</span></a>
                  ${trailing}
                </div>`;
            })
            .join("");

        let html = "";
        if (today.length) html += `<section><h2 class="notif-group-title">Today</h2>${renderRows(today)}</section>`;
        if (earlier.length) html += `<section><h2 class="notif-group-title">Earlier</h2>${renderRows(earlier)}</section>`;
        list.innerHTML = html;

        list.querySelectorAll("[data-notif-follow]").forEach((fb) =>
          fb.addEventListener("click", () => toggleFollow(fb.dataset.notifFollow, fb))
        );
      } catch (e) {
        list.innerHTML = `<div class="alert-error">${esc(e.message)}</div>`;
      }
    }

    btn.addEventListener("click", async () => {
      try {
        await api("/api/notifications/read", { method: "POST", json: {} });
        toast("All caught up");
        load();
      } catch (err) {
        toast(err.message);
      }
    });

    load();
  }

  // --- Pages: Login / Signup ---
  function initLoginPage() {
    const err = document.getElementById("auth-error");
    document.querySelectorAll("[data-fill-user]").forEach((btn) =>
      btn.addEventListener("click", () => {
        document.getElementById("login-username").value = btn.dataset.fillUser;
        document.getElementById("login-password").value = "password123";
      })
    );
    document.getElementById("login-form").addEventListener("submit", async (e) => {
      e.preventDefault();
      err.classList.add("hidden");
      try {
        await api("/api/auth/login", {
          method: "POST",
          json: {
            username: document.getElementById("login-username").value,
            password: document.getElementById("login-password").value,
          },
        });
        const next = new URLSearchParams(window.location.search).get("next") || "/";
        window.location.href = next.startsWith("/") ? next : "/";
      } catch (ex) {
        err.textContent = ex.message;
        err.classList.remove("hidden");
      }
    });
  }

  function initSignupPage() {
    const err = document.getElementById("auth-error");
    document.getElementById("signup-form").addEventListener("submit", async (e) => {
      e.preventDefault();
      err.classList.add("hidden");
      try {
        await api("/api/auth/signup", {
          method: "POST",
          json: {
            username: document.getElementById("signup-username").value,
            email: document.getElementById("signup-email").value,
            password: document.getElementById("signup-password").value,
            bio: document.getElementById("signup-bio").value,
          },
        });
        window.location.href = "/";
      } catch (ex) {
        err.textContent = ex.message;
        err.classList.remove("hidden");
      }
    });
  }

  document.addEventListener("DOMContentLoaded", () => {
    initChrome();
    bindGlobalModals();
    bindStoryControls();
  });

  return {
    initFeedPage,
    initReelsPage,
    initExplorePage,
    initProfilePage,
    initPostDetailPage,
    initUploadPage,
    initNotificationsPage,
    initLoginPage,
    initSignupPage,
  };
})();
