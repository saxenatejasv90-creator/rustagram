window.Rustagram = (() => {
  const me = () => window.__RUSTAGRAM_USER__;
  const esc = (s) =>
    String(s ?? "")
      .replace(/&/g, "&amp;")
      .replace(/</g, "&lt;")
      .replace(/>/g, "&gt;")
      .replace(/"/g, "&quot;")
      .replace(/'/g, "&#39;");

  const relTime = (iso) => {
    const diff = Math.max(0, (Date.now() - new Date(iso).getTime()) / 1000);
    if (diff < 60) return "just now";
    if (diff < 3600) return `${Math.floor(diff / 60)}m`;
    if (diff < 86400) return `${Math.floor(diff / 3600)}h`;
    return `${Math.floor(diff / 86400)}d`;
  };

  function toast(msg) {
    const el = document.getElementById("toast");
    if (!el) return;
    el.textContent = msg;
    el.classList.remove("hidden");
    clearTimeout(toast._t);
    toast._t = setTimeout(() => el.classList.add("hidden"), 2400);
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
      if (res.status === 401 && url !== "/api/auth/login" && url !== "/api/auth/signup") {
        toast("Please log in first.");
      }
      throw new Error((data && data.error) || `Request failed (${res.status})`);
    }
    return data;
  }

  function initThemeAndNav() {
    const toggle = () => {
      const cur = document.documentElement.getAttribute("data-theme") || "dark";
      const next = cur === "dark" ? "light" : "dark";
      document.documentElement.setAttribute("data-theme", next);
      localStorage.setItem("rustagram_theme", next);
    };
    document.getElementById("theme-toggle")?.addEventListener("click", toggle);
    document.getElementById("theme-toggle-mobile")?.addEventListener("click", toggle);
    document.getElementById("logout-btn")?.addEventListener("click", async () => {
      await api("/api/auth/logout", { method: "POST" });
      window.location.href = "/login";
    });
  }

  function updateUnreadBadges(count) {
    const desktop = document.getElementById("nav-unread-badge");
    const mobile = document.getElementById("mobile-unread-dot");
    [desktop, mobile].forEach((el) => {
      if (!el) return;
      el.textContent = String(count);
      el.classList.toggle("hidden", count <= 0);
    });
  }

  // --- Comments Modal ---
  let activeCommentPostId = null;
  let activeCommentCallback = null;

  async function openCommentsModal(postId, onAdded) {
    activeCommentPostId = postId;
    activeCommentCallback = onAdded;
    const modal = document.getElementById("comments-modal");
    const list = document.getElementById("modal-comments-list");
    modal.classList.remove("hidden");
    list.innerHTML = `<div class="loading-pill">Loading comments...</div>`;
    try {
      const data = await api(`/api/posts/${postId}/comments`);
      renderCommentsInto(list, data.comments);
    } catch (e) {
      list.innerHTML = `<div class="alert-error">${esc(e.message)}</div>`;
    }
  }

  function renderCommentsInto(container, comments) {
    if (!comments.length) {
      container.innerHTML = `<p class="muted small center">No comments yet. Be the first!</p>`;
      return;
    }
    container.innerHTML = comments
      .map(
        (c) => `
      <div class="user-row">
        <a href="/u/${esc(c.username)}"><img src="${esc(c.avatar_url)}" class="avatar-xs" alt="${esc(c.username)}"></a>
        <div class="user-row-info">
          <div class="comment-line"><a href="/u/${esc(c.username)}"><strong>${esc(c.username)}</strong></a>${esc(c.body)}</div>
          <span class="muted tiny">${relTime(c.created_at)}</span>
        </div>
      </div>`
      )
      .join("");
  }

  function bindGlobalModals() {
    document.querySelectorAll("[data-close-comments]").forEach((el) =>
      el.addEventListener("click", () => {
        document.getElementById("comments-modal")?.classList.add("hidden");
      })
    );
    document.getElementById("modal-comment-form")?.addEventListener("submit", async (e) => {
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
        const data = await api(`/api/posts/${activeCommentPostId}/comments`);
        renderCommentsInto(document.getElementById("modal-comments-list"), data.comments);
        if (activeCommentCallback) activeCommentCallback(res.comments_count, res.comment);
      } catch (err) {
        toast(err.message);
      }
    });
  }

  // --- Stories Viewer ---
  let storyGroups = [];
  let activeGroupIdx = 0;
  let activeStoryIdx = 0;

  function openStoryGroup(idx) {
    activeGroupIdx = idx;
    activeStoryIdx = 0;
    document.getElementById("story-modal").classList.remove("hidden");
    showActiveStory();
  }

  async function showActiveStory() {
    const group = storyGroups[activeGroupIdx];
    if (!group) return closeStory();
    const story = group.stories[activeStoryIdx];
    if (!story) return closeStory();

    document.getElementById("story-avatar").src = group.avatar_url;
    document.getElementById("story-username").textContent = group.username;
    document.getElementById("story-time").textContent = relTime(story.created_at);

    const bars = document.getElementById("story-progress-bars");
    bars.innerHTML = group.stories
      .map((_, i) => `<div class="story-bar"><span style="width:${i < activeStoryIdx ? 100 : 0}%"></span></div>`)
      .join("");

    const video = document.getElementById("story-video");
    video.src = story.media_url;
    video.currentTime = 0;
    video.play().catch(() => {});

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
        const ring = document.querySelector(`[data-story-ring="${group.user_id}"]`);
        if (ring && group.all_viewed) ring.classList.add("viewed");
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
  }

  // --- Shared Follow / Like Helpers ---
  async function toggleLike(postId, btn, countEl) {
    if (!me()) {
      window.location.href = "/login";
      return;
    }
    const liked = btn.classList.contains("liked");
    btn.classList.toggle("liked", !liked);
    try {
      const res = await api(`/api/posts/${postId}/like`, { method: liked ? "DELETE" : "POST" });
      btn.classList.toggle("liked", res.liked);
      btn.innerHTML = res.liked ? "&#9829;" : "&#9825;";
      if (countEl) countEl.textContent = countEl.dataset.short ? String(res.likes_count) : `${res.likes_count} ${res.likes_count === 1 ? "like" : "likes"}`;
    } catch (e) {
      btn.classList.toggle("liked", liked);
      toast(e.message);
    }
  }

  async function toggleFollow(username, btn, onDone) {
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
      btn.textContent = res.following ? "Following" : "Follow";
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
            <a href="/u/${esc(me().username)}" class="user-row-name">${esc(me().username)}</a>
            <span class="user-row-sub">Signed in locally</span>
          </div>
          <a href="/upload" class="btn-link">Upload</a>
        </div>`;
    } else {
      railAcct.innerHTML = `
        <p class="small" style="margin:0 0 10px">Log in to like, comment, follow, and upload your own fake videos.</p>
        <div style="display:flex;gap:8px">
          <a href="/login" class="btn-primary btn-sm" style="flex:1;text-align:center">Log in</a>
          <a href="/signup" class="btn-secondary btn-sm" style="flex:1;text-align:center">Sign up</a>
        </div>`;
    }

    // Stories
    try {
      const sdata = await api("/api/stories");
      storyGroups = sdata.story_groups || [];
      if (!storyGroups.length) {
        strip.innerHTML = `<span class="muted small">No active stories right now.</span>`;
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

    // Suggested users
    try {
      const edata = await api("/api/explore");
      const users = (edata.suggested_users || []).slice(0, 5);
      railSug.innerHTML = users
        .map(
          (u) => `
        <div class="user-row">
          <a href="/u/${esc(u.username)}"><img src="${esc(u.avatar_url)}" class="avatar-sm" alt=""></a>
          <div class="user-row-info">
            <a href="/u/${esc(u.username)}" class="user-row-name">${esc(u.username)}</a>
            <span class="user-row-sub">${u.followers_count} followers</span>
          </div>
          <button type="button" class="btn-pill btn-sm ${u.is_following ? "following" : ""}" data-follow-user="${esc(u.username)}">${u.is_following ? "Following" : "Follow"}</button>
        </div>`
        )
        .join("");
      railSug.querySelectorAll("[data-follow-user]").forEach((btn) =>
        btn.addEventListener("click", () => toggleFollow(btn.dataset.followUser, btn))
      );
    } catch (_) {
      railSug.innerHTML = `<span class="muted small">Could not load suggestions.</span>`;
    }

    // Feed posts
    try {
      const fdata = await api("/api/feed");
      const posts = fdata.posts || [];
      if (!posts.length) {
        feedList.innerHTML = `<div class="card center"><p class="muted">No posts yet. <a href="/upload" class="btn-link">Upload the first video!</a></p></div>`;
        return;
      }
      feedList.innerHTML = posts
        .map(
          (p) => `
        <article class="post-card" data-post-id="${p.id}">
          <div class="post-header">
            <a href="/u/${esc(p.username)}" class="post-author">
              <img src="${esc(p.avatar_url)}" class="avatar-sm" alt="${esc(p.username)}">
              <span>${esc(p.username)}</span>
            </a>
            ${p.is_reel ? `<a href="/reels" class="chip tiny">Reel</a>` : ""}
          </div>
          <div class="post-media-wrap" data-video-toggle>
            <video src="${esc(p.video_url)}" playsinline muted loop preload="metadata"></video>
            <span class="media-badge">DEMO VIDEO</span>
            <button type="button" class="mute-btn" data-mute-btn aria-label="Toggle mute">&#128263;</button>
          </div>
          <div class="post-actions">
            <button type="button" class="action-btn ${p.liked_by_me ? "liked" : ""}" data-like-btn="${p.id}" aria-label="Like">${p.liked_by_me ? "&#9829;" : "&#9825;"}</button>
            <button type="button" class="action-btn" data-open-comments="${p.id}" aria-label="Comments">&#128172;</button>
            <a href="/posts/${p.id}" class="action-btn" aria-label="Open post" style="margin-left:auto">&#8599;</a>
          </div>
          <div class="post-body">
            <div class="post-likes" id="likes-count-${p.id}">${p.likes_count} ${p.likes_count === 1 ? "like" : "likes"}</div>
            <div class="post-caption"><a href="/u/${esc(p.username)}"><strong>${esc(p.username)}</strong></a>${esc(p.caption)}</div>
            <button type="button" class="muted small" data-open-comments="${p.id}" id="comments-toggle-${p.id}">
              ${p.comments_count > 0 ? `View all ${p.comments_count} comments` : "Add a comment"}
            </button>
            <div class="comments-preview" id="comments-preview-${p.id}"></div>
            <div class="post-time">${relTime(p.created_at)} ago</div>
          </div>
          <form class="comment-form" data-inline-comment="${p.id}">
            <input type="text" placeholder="Add a comment..." maxlength="400" required>
            <button type="submit" class="btn-link">Post</button>
          </form>
        </article>`
        )
        .join("");

      const io = new IntersectionObserver(
        (entries) => {
          entries.forEach((en) => {
            const v = en.target;
            if (en.isIntersecting) v.play().catch(() => {});
            else v.pause();
          });
        },
        { threshold: 0.55 }
      );

      feedList.querySelectorAll(".post-media-wrap").forEach((wrap) => {
        const video = wrap.querySelector("video");
        io.observe(video);
        wrap.addEventListener("click", (e) => {
          if (e.target.closest("[data-mute-btn]")) return;
          if (video.paused) video.play().catch(() => {});
          else video.pause();
        });
        const mute = wrap.querySelector("[data-mute-btn]");
        mute.addEventListener("click", (e) => {
          e.stopPropagation();
          video.muted = !video.muted;
          mute.innerHTML = video.muted ? "&#128263;" : "&#128266;";
        });
      });

      feedList.querySelectorAll("[data-like-btn]").forEach((btn) => {
        const id = Number(btn.dataset.likeBtn);
        btn.addEventListener("click", () => toggleLike(id, btn, document.getElementById(`likes-count-${id}`)));
      });

      feedList.querySelectorAll("[data-open-comments]").forEach((btn) => {
        const id = Number(btn.dataset.openComments);
        btn.addEventListener("click", () =>
          openCommentsModal(id, (count) => {
            const t = document.getElementById(`comments-toggle-${id}`);
            if (t) t.textContent = `View all ${count} comments`;
          })
        );
      });

      feedList.querySelectorAll("[data-inline-comment]").forEach((form) => {
        const id = Number(form.dataset.inlineComment);
        form.addEventListener("submit", async (e) => {
          e.preventDefault();
          const input = form.querySelector("input");
          const body = input.value.trim();
          if (!body) return;
          try {
            const res = await api(`/api/posts/${id}/comments`, { method: "POST", json: { body } });
            input.value = "";
            const preview = document.getElementById(`comments-preview-${id}`);
            const line = document.createElement("div");
            line.className = "comment-line";
            line.innerHTML = `<strong>${esc(res.comment.username)}</strong>${esc(res.comment.body)}`;
            preview.appendChild(line);
            const t = document.getElementById(`comments-toggle-${id}`);
            if (t) t.textContent = `View all ${res.comments_count} comments`;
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
    try {
      const data = await api("/api/reels");
      const reels = data.reels || [];
      if (!reels.length) {
        vp.innerHTML = `<div class="card">No reels available yet.</div>`;
        return;
      }
      vp.innerHTML = reels
        .map(
          (r) => `
        <section class="reel-slide" data-reel-id="${r.id}">
          <div class="reel-frame">
            <video src="${esc(r.video_url)}" playsinline muted loop preload="metadata"></video>
            <div class="reel-paused-icon hidden">&#9654;</div>
            <div class="reel-overlay-bottom">
              <div class="reel-user">
                <a href="/u/${esc(r.username)}" style="display:flex;align-items:center;gap:8px">
                  <img src="${esc(r.avatar_url)}" class="avatar-xs" alt="">
                  <span>@${esc(r.username)}</span>
                </a>
                ${me()?.username === r.username ? "" : `<button type="button" class="btn-pill btn-sm ${r.followed_by_me ? "following" : ""}" data-follow-user="${esc(r.username)}">${r.followed_by_me ? "Following" : "Follow"}</button>`}
              </div>
              <p class="reel-caption">${esc(r.caption)}</p>
            </div>
            <div class="reel-overlay-right">
              <button type="button" class="reel-ctrl ${r.liked_by_me ? "liked" : ""}" data-reel-like="${r.id}">
                <span class="big">${r.liked_by_me ? "&#9829;" : "&#9825;"}</span>
                <span data-short="1" id="reel-likes-${r.id}">${r.likes_count}</span>
              </button>
              <button type="button" class="reel-ctrl" data-reel-comments="${r.id}">
                <span class="big">&#128172;</span>
                <span id="reel-comments-${r.id}">${r.comments_count}</span>
              </button>
              <button type="button" class="reel-ctrl" data-reel-mute>
                <span class="big">&#128263;</span>
                <span>Sound</span>
              </button>
              <a href="/posts/${r.id}" class="reel-ctrl">
                <span class="big">&#8599;</span>
                <span>Post</span>
              </a>
            </div>
          </div>
        </section>`
        )
        .join("");

      const io = new IntersectionObserver(
        (entries) => {
          entries.forEach((en) => {
            const video = en.target.querySelector("video");
            if (en.isIntersecting) video.play().catch(() => {});
            else video.pause();
          });
        },
        { root: vp, threshold: 0.6 }
      );

      vp.querySelectorAll(".reel-slide").forEach((slide) => {
        io.observe(slide);
        const frame = slide.querySelector(".reel-frame");
        const video = slide.querySelector("video");
        const pausedIcon = slide.querySelector(".reel-paused-icon");
        frame.addEventListener("click", (e) => {
          if (e.target.closest("button, a")) return;
          if (video.paused) { video.play().catch(() => {}); pausedIcon.classList.add("hidden"); }
          else { video.pause(); pausedIcon.classList.remove("hidden"); }
        });
        const muteBtn = slide.querySelector("[data-reel-mute]");
        muteBtn.addEventListener("click", () => {
          video.muted = !video.muted;
          muteBtn.querySelector(".big").innerHTML = video.muted ? "&#128263;" : "&#128266;";
        });
      });

      vp.querySelectorAll("[data-reel-like]").forEach((btn) => {
        const id = Number(btn.dataset.reelLike);
        btn.addEventListener("click", async () => {
          if (!me()) { window.location.href = "/login"; return; }
          const liked = btn.classList.contains("liked");
          try {
            const res = await api(`/api/posts/${id}/like`, { method: liked ? "DELETE" : "POST" });
            btn.classList.toggle("liked", res.liked);
            btn.querySelector(".big").innerHTML = res.liked ? "&#9829;" : "&#9825;";
            document.getElementById(`reel-likes-${id}`).textContent = String(res.likes_count);
          } catch (e) { toast(e.message); }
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

      vp.querySelectorAll("[data-follow-user]").forEach((btn) =>
        btn.addEventListener("click", () => toggleFollow(btn.dataset.followUser, btn))
      );
    } catch (e) {
      vp.innerHTML = `<div class="alert-error">${esc(e.message)}</div>`;
    }
  }

  // --- Page: Explore & Search ---
  async function initExplorePage() {
    const input = document.getElementById("search-input");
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
          <a href="/u/${esc(u.username)}" class="user-row-name">${esc(u.username)}</a>
          <span class="muted tiny">${u.followers_count} followers</span>
          <button type="button" class="btn-pill btn-sm ${u.is_following ? "following" : ""}" data-follow-user="${esc(u.username)}">${u.is_following ? "Following" : "Follow"}</button>
        </div>`
        )
        .join("");
      sugGrid.querySelectorAll("[data-follow-user]").forEach((btn) =>
        btn.addEventListener("click", () => toggleFollow(btn.dataset.followUser, btn))
      );

      grid.innerHTML = (data.posts || [])
        .map(
          (p) => `
        <a href="/posts/${p.id}" class="grid-tile">
          <video src="${esc(p.video_url)}" muted loop playsinline preload="metadata"></video>
          <div class="grid-overlay">
            <span>&#9829; ${p.likes_count}</span>
            <span>&#128172; ${p.comments_count}</span>
          </div>
        </a>`
        )
        .join("");
      grid.querySelectorAll(".grid-tile").forEach((t) => {
        const v = t.querySelector("video");
        t.addEventListener("mouseenter", () => v.play().catch(() => {}));
        t.addEventListener("mouseleave", () => v.pause());
      });
    } catch (e) {
      grid.innerHTML = `<div class="alert-error">${esc(e.message)}</div>`;
    }

    let timer;
    input.addEventListener("input", () => {
      clearTimeout(timer);
      const q = input.value.trim();
      if (!q) { results.classList.add("hidden"); results.innerHTML = ""; return; }
      timer = setTimeout(async () => {
        try {
          const s = await api(`/api/search?q=${encodeURIComponent(q)}`);
          results.classList.remove("hidden");
          if (!s.users.length) {
            results.innerHTML = `<p class="muted small" style="margin:4px">No users matching "${esc(q)}".</p>`;
            return;
          }
          results.innerHTML = s.users
            .map(
              (u) => `
            <div class="user-row">
              <a href="/u/${esc(u.username)}"><img src="${esc(u.avatar_url)}" class="avatar-sm" alt=""></a>
              <div class="user-row-info">
                <a href="/u/${esc(u.username)}" class="user-row-name">${esc(u.username)}</a>
                <span class="user-row-sub">${esc(u.bio || `${u.followers_count} followers`)}</span>
              </div>
              <button type="button" class="btn-pill btn-sm ${u.is_following ? "following" : ""}" data-follow-user="${esc(u.username)}">${u.is_following ? "Following" : "Follow"}</button>
            </div>`
            )
            .join("");
          results.querySelectorAll("[data-follow-user]").forEach((btn) =>
            btn.addEventListener("click", () => toggleFollow(btn.dataset.followUser, btn))
          );
        } catch (err) { toast(err.message); }
      }, 180);
    });
  }

  // --- Page: Profile ---
  async function initProfilePage() {
    const root = document.getElementById("profile-root");
    const username = root.dataset.profileUsername;
    let selectedAvatar = "/static/avatars/default.svg";

    async function render() {
      try {
        const d = await api(`/api/users/${encodeURIComponent(username)}`);
        const u = d.user;
        selectedAvatar = u.avatar_url;
        root.innerHTML = `
          <div class="profile-header">
            <img src="${esc(u.avatar_url)}" class="avatar-lg" alt="${esc(u.username)}">
            <div class="profile-meta">
              <div class="profile-top">
                <h1>${esc(u.username)}</h1>
                ${
                  d.is_self
                    ? `<button type="button" class="btn-secondary btn-sm" id="open-edit-profile">Edit profile</button>`
                    : `<button type="button" class="btn-pill ${d.is_following ? "following" : ""}" id="profile-follow-btn">${d.is_following ? "Following" : "Follow"}</button>`
                }
              </div>
              <div class="profile-stats">
                <span><strong>${d.posts_count}</strong> posts</span>
                <span><strong id="profile-followers-count">${d.followers_count}</strong> followers</span>
                <span><strong>${d.following_count}</strong> following</span>
              </div>
              <p class="small" style="margin:0">${esc(u.bio || "No bio yet.")}</p>
            </div>
          </div>
          ${
            d.posts.length
              ? `<div class="media-grid">${d.posts
                  .map(
                    (p) => `
                <a href="/posts/${p.id}" class="grid-tile">
                  <video src="${esc(p.video_url)}" muted loop playsinline preload="metadata"></video>
                  <div class="grid-overlay">
                    <span>&#9829; ${p.likes_count}</span>
                    <span>&#128172; ${p.comments_count}</span>
                  </div>
                </a>`
                  )
                  .join("")}</div>`
              : `<div class="card center muted">No posts yet.</div>`
          }`;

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
        toast("Profile updated!");
        render();
      } catch (err) { toast(err.message); }
    });

    render();
  }

  // --- Page: Post Detail ---
  async function initPostDetailPage() {
    const root = document.getElementById("post-detail-root");
    const postId = Number(root.dataset.postId);
    try {
      const d = await api(`/api/posts/${postId}`);
      const p = d.post;
      root.innerHTML = `
        <div class="post-detail-grid">
          <div class="post-detail-video">
            <video src="${esc(p.video_url)}" controls autoplay muted loop playsinline></video>
          </div>
          <div class="post-detail-side">
            <div class="post-header" style="border-bottom:1px solid var(--border)">
              <a href="/u/${esc(p.username)}" class="post-author">
                <img src="${esc(p.avatar_url)}" class="avatar-sm" alt="">
                <span>${esc(p.username)}</span>
              </a>
              <span class="muted tiny">${relTime(p.created_at)} ago</span>
            </div>
            <div class="comments-scroll" id="detail-comments"></div>
            <div class="post-actions">
              <button type="button" class="action-btn ${p.liked_by_me ? "liked" : ""}" id="detail-like">${p.liked_by_me ? "&#9829;" : "&#9825;"}</button>
              <strong id="detail-likes-count">${p.likes_count} ${p.likes_count === 1 ? "like" : "likes"}</strong>
            </div>
            <form class="comment-form" id="detail-comment-form">
              <input type="text" placeholder="Add a comment..." maxlength="400" required>
              <button type="submit" class="btn-link">Post</button>
            </form>
          </div>
        </div>`;

      const list = document.getElementById("detail-comments");
      renderCommentsInto(list, d.comments);
      if (p.caption) {
        const cap = document.createElement("div");
        cap.className = "comment-line";
        cap.style.paddingBottom = "8px";
        cap.style.borderBottom = "1px solid var(--border)";
        cap.innerHTML = `<strong>${esc(p.username)}</strong>${esc(p.caption)}`;
        list.prepend(cap);
      }

      document.getElementById("detail-like").addEventListener("click", (e) =>
        toggleLike(postId, e.currentTarget, document.getElementById("detail-likes-count"))
      );
      document.getElementById("detail-comment-form").addEventListener("submit", async (e) => {
        e.preventDefault();
        const input = e.currentTarget.querySelector("input");
        const body = input.value.trim();
        if (!body) return;
        try {
          await api(`/api/posts/${postId}/comments`, { method: "POST", json: { body } });
          input.value = "";
          const refreshed = await api(`/api/posts/${postId}/comments`);
          renderCommentsInto(list, refreshed.comments);
        } catch (err) { toast(err.message); }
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
    const form = document.getElementById("upload-form");
    const errBox = document.getElementById("upload-error");
    const submitBtn = document.getElementById("upload-submit");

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
        errBox.textContent = "Please choose a video file first.";
        errBox.classList.remove("hidden");
        return;
      }
      const fd = new FormData();
      fd.append("video", f);
      fd.append("caption", document.getElementById("upload-caption").value);
      fd.append("is_reel", document.getElementById("upload-is-reel").checked ? "true" : "false");

      submitBtn.disabled = true;
      submitBtn.textContent = "Uploading...";
      try {
        const res = await api("/api/posts", { method: "POST", body: fd });
        window.location.href = `/posts/${res.post.id}`;
      } catch (err) {
        errBox.textContent = err.message;
        errBox.classList.remove("hidden");
        submitBtn.disabled = false;
        submitBtn.textContent = "Share video";
      }
    });
  }

  // --- Page: Notifications ---
  async function initNotificationsPage() {
    const list = document.getElementById("notifications-list");
    const btn = document.getElementById("mark-read-btn");

    async function load() {
      try {
        const d = await api("/api/notifications");
        updateUnreadBadges(d.unread_count || 0);
        if (!d.notifications.length) {
          list.innerHTML = `<p class="muted small center">You're all caught up!</p>`;
          return;
        }
        list.innerHTML = d.notifications
          .map((n) => {
            let text = "";
            if (n.type === "like") text = `liked your post.`;
            else if (n.type === "comment") text = `commented: "${esc(n.comment_preview || "")}"`;
            else text = `started following you.`;
            const href = n.post_id ? `/posts/${n.post_id}` : `/u/${esc(n.actor_username)}`;
            return `
              <a href="${href}" class="notif-row ${n.read_at ? "" : "unread"}">
                <img src="${esc(n.actor_avatar_url)}" class="avatar-sm" alt="">
                <div class="notif-text"><strong>${esc(n.actor_username)}</strong> ${text} <span class="muted tiny">&middot; ${relTime(n.created_at)}</span></div>
                ${n.read_at ? "" : `<span class="notif-dot"></span>`}
              </a>`;
          })
          .join("");
      } catch (e) {
        list.innerHTML = `<div class="alert-error">${esc(e.message)}</div>`;
      }
    }

    btn.addEventListener("click", async () => {
      try {
        await api("/api/notifications/read", { method: "POST", json: {} });
        toast("All notifications marked as read.");
        load();
      } catch (err) { toast(err.message); }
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
    initThemeAndNav();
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
