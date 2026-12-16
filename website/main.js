/* TiyaTube website interactivity */
(() => {
  const REPO = "jcksprwx/TiyaTube";
  const RELEASES_API = `https://api.github.com/repos/${REPO}/releases?per_page=10`;
  const REPO_API = `https://api.github.com/repos/${REPO}`;

  // 0. Page loading animation
  const loader = document.getElementById("page-loader");
  const finishLoad = () => {
    document.body.classList.add("is-loaded");
    if (!loader || loader.classList.contains("is-done")) return;
    loader.classList.add("is-done");
    setTimeout(() => loader.remove(), 500);
  };
  if (window.matchMedia("(prefers-reduced-motion: reduce)").matches) {
    finishLoad();
  } else {
    const start = performance.now();
    const onReady = () => {
      const wait = Math.max(0, 360 - (performance.now() - start));
      setTimeout(finishLoad, wait);
    };
    if (document.readyState === "complete") onReady();
    else window.addEventListener("load", onReady, { once: true });
    setTimeout(finishLoad, 1600);
  }

  // 1. Floating frosted nav on scroll
  const nav = document.getElementById("nav");
  if (nav) {
    const onScroll = () => nav.classList.toggle("is-scrolled", window.scrollY > 18);
    onScroll();
    window.addEventListener("scroll", onScroll, { passive: true });
  }

  // 2. Full-page crimson-violet drifting lightwaves & particles canvas
  const bgCanvas = document.getElementById("bg-canvas");
  if (bgCanvas && bgCanvas.getContext) {
    const bctx = bgCanvas.getContext("2d");
    const reduced = window.matchMedia("(prefers-reduced-motion: reduce)").matches;
    let bw = 0, bh = 0, bt = 0;
    const count = 38;
    const dots = Array.from({ length: count }, (_, i) => ({
      x: Math.random(),
      y: Math.random(),
      r: 1.2 + (i % 4) * 0.65,
      vx: (Math.random() - 0.5) * 0.00035,
      vy: -0.00018 - Math.random() * 0.00035,
      hue: i % 2 === 0 ? "255, 0, 51" : "138, 80, 255",
      a: 0.25 + (i % 5) * 0.1,
    }));
    const resizeBg = () => {
      const dpr = Math.min(window.devicePixelRatio || 1, 1.5);
      bw = bgCanvas.width = Math.max(1, Math.floor(window.innerWidth * dpr));
      bh = bgCanvas.height = Math.max(1, Math.floor(window.innerHeight * dpr));
    };
    const drawBg = (step) => {
      if (!bw || !bh) return;
      bctx.clearRect(0, 0, bw, bh);

      // Soft sweeping crimson & violet cinema light ribbons
      const rx = bw * (0.22 + Math.sin(bt * 0.35) * 0.14);
      const ry = bh * (0.28 + Math.cos(bt * 0.27) * 0.14);
      const rg = bctx.createRadialGradient(rx, ry, 0, rx, ry, Math.max(bw, bh) * 0.42);
      rg.addColorStop(0, "rgba(255, 0, 51, 0.16)");
      rg.addColorStop(0.5, "rgba(255, 0, 51, 0.04)");
      rg.addColorStop(1, "rgba(5, 5, 8, 0)");
      bctx.fillStyle = rg;
      bctx.fillRect(0, 0, bw, bh);

      const vx = bw * (0.78 + Math.cos(bt * 0.3) * 0.14);
      const vy = bh * (0.68 + Math.sin(bt * 0.24) * 0.14);
      const vg = bctx.createRadialGradient(vx, vy, 0, vx, vy, Math.max(bw, bh) * 0.44);
      vg.addColorStop(0, "rgba(122, 60, 245, 0.18)");
      vg.addColorStop(0.5, "rgba(122, 60, 245, 0.05)");
      vg.addColorStop(1, "rgba(5, 5, 8, 0)");
      bctx.fillStyle = vg;
      bctx.fillRect(0, 0, bw, bh);

      // Drifting glowing particles
      const dpr = Math.min(window.devicePixelRatio || 1, 1.5);
      for (let i = 0; i < dots.length; i++) {
        const d = dots[i];
        if (step) {
          d.x += d.vx;
          d.y += d.vy;
          if (d.y < -0.02) { d.y = 1.02; d.x = Math.random(); }
          if (d.x < -0.02) d.x = 1.02;
          if (d.x > 1.02) d.x = -0.02;
        }
        const px = d.x * bw;
        const py = d.y * bh;
        bctx.beginPath();
        bctx.arc(px, py, d.r * dpr, 0, Math.PI * 2);
        bctx.fillStyle = `rgba(${d.hue}, ${d.a})`;
        bctx.fill();
      }
    };
    resizeBg();
    drawBg(false);
    window.addEventListener("resize", () => { resizeBg(); drawBg(false); }, { passive: true });
    if (!reduced) {
      let braf = 0;
      const tickBg = () => {
        bt += 0.014;
        drawBg(true);
        braf = requestAnimationFrame(tickBg);
      };
      braf = requestAnimationFrame(tickBg);
      document.addEventListener("visibilitychange", () => {
        if (document.hidden) cancelAnimationFrame(braf);
        else braf = requestAnimationFrame(tickBg);
      });
    }
  }

  // 2b. Ambient crimson-violet hero gradient canvas
  const canvas = document.querySelector(".hero__bg");
  if (canvas && canvas.getContext) {
    const ctx = canvas.getContext("2d");
    const reduced = window.matchMedia("(prefers-reduced-motion: reduce)").matches;
    let w = 0, h = 0, t = 0;
    const resize = () => {
      const dpr = Math.min(window.devicePixelRatio || 1, 1.5);
      w = canvas.width = Math.max(1, Math.floor(canvas.clientWidth * dpr));
      h = canvas.height = Math.max(1, Math.floor(canvas.clientHeight * dpr));
    };
    const draw = () => {
      if (!w || !h) return;
      ctx.clearRect(0, 0, w, h);
      const x1 = w * (0.30 + Math.sin(t * 0.4) * 0.09);
      const y1 = h * (0.22 + Math.cos(t * 0.35) * 0.05);
      const g1 = ctx.createRadialGradient(x1, y1, 0, x1, y1, w * 0.56);
      g1.addColorStop(0, "rgba(255, 0, 51, 0.36)");
      g1.addColorStop(0.55, "rgba(255, 0, 51, 0.08)");
      g1.addColorStop(1, "rgba(5, 5, 8, 0)");
      ctx.fillStyle = g1;
      ctx.fillRect(0, 0, w, h);

      const x2 = w * (0.70 + Math.cos(t * 0.32) * 0.09);
      const y2 = h * (0.30 + Math.sin(t * 0.28) * 0.06);
      const g2 = ctx.createRadialGradient(x2, y2, 0, x2, y2, w * 0.54);
      g2.addColorStop(0, "rgba(122, 60, 245, 0.36)");
      g2.addColorStop(0.55, "rgba(122, 60, 245, 0.08)");
      g2.addColorStop(1, "rgba(5, 5, 8, 0)");
      ctx.fillStyle = g2;
      ctx.fillRect(0, 0, w, h);
    };
    resize();
    draw();
    canvas.classList.add("is-ready");
    window.addEventListener("resize", () => { resize(); draw(); }, { passive: true });
    if (!reduced) {
      let raf = 0;
      const tick = () => {
        t += 0.012;
        draw();
        raf = requestAnimationFrame(tick);
      };
      raf = requestAnimationFrame(tick);
      document.addEventListener("visibilitychange", () => {
        if (document.hidden) cancelAnimationFrame(raf);
        else raf = requestAnimationFrame(tick);
      });
    }
  }

  // 3. Bento card pointer spotlight
  document.querySelectorAll(".card").forEach((card) => {
    card.addEventListener("pointermove", (e) => {
      const r = card.getBoundingClientRect();
      card.style.setProperty("--mx", `${e.clientX - r.left}px`);
      card.style.setProperty("--my", `${e.clientY - r.top}px`);
    });
  });

  // 4. Interactive Hero Player Stage toggle
  const playBtn = document.getElementById("stage-play");
  const progBar = document.getElementById("stage-prog");
  const timeTxt = document.getElementById("stage-time");
  if (playBtn && progBar && timeTxt) {
    let playing = true;
    let pct = 58;
    setInterval(() => {
      if (!playing) return;
      pct = pct >= 98 ? 12 : pct + 0.5;
      progBar.style.width = `${pct}%`;
      const secs = Math.floor((pct / 100) * 740);
      const m = Math.floor(secs / 60);
      const s = String(secs % 60).padStart(2, "0");
      timeTxt.textContent = `${m}:${s} / 12:20`;
    }, 500);
    playBtn.addEventListener("click", () => {
      playing = !playing;
      playBtn.textContent = playing ? "⏸ Pause" : "▶ Play";
    });
  }

  // 5. Interactive Showcase Tabs
  const tabBtns = document.querySelectorAll("[data-tab]");
  const panes = document.querySelectorAll("[data-pane]");
  tabBtns.forEach((btn) => {
    btn.addEventListener("click", () => {
      const target = btn.getAttribute("data-tab");
      tabBtns.forEach((b) => {
        const active = b.getAttribute("data-tab") === target;
        b.classList.toggle("is-active", active);
        b.setAttribute("aria-selected", active ? "true" : "false");
      });
      panes.forEach((p) => p.classList.toggle("is-active", p.getAttribute("data-pane") === target));
    });
  });

  // 6. Interactive Theme Studio Preview
  const presets = {
    "tiyatube-red": { bg: "#0a0a0f", side: "#0e0e15", card: "#14141e", text: "#f6f6fc", border: "rgba(255,255,255,0.1)", accent: "#ff0033", sec: "#7a3cf5" },
    "midnight":     { bg: "#07090f", side: "#0a0d16", card: "#101524", text: "#f8fafc", border: "rgba(255,255,255,0.1)", accent: "#3ea6ff", sec: "#6366f1" },
    "violet":       { bg: "#0b0814", side: "#100b1d", card: "#181329", text: "#f3e8ff", border: "rgba(192,132,252,0.2)", accent: "#8b5cf6", sec: "#ec4899" },
    "ocean":        { bg: "#07111a", side: "#0a1724", card: "#102233", text: "#ecfeff", border: "rgba(56,189,248,0.2)", accent: "#06b6d4", sec: "#3b82f6" },
    "light":        { bg: "#f6f7fb", side: "#eef0f6", card: "#ffffff", text: "#111827", border: "rgba(17,24,39,0.12)", accent: "#ff0033", sec: "#7a3cf5" },
    "win-native":   { bg: "#1c1c1e", side: "#242427", card: "#2b2b2f", text: "#f4f4f5", border: "rgba(255,255,255,0.12)", accent: "#0078d4", sec: "#60cdff" }
  };
  const preview = document.getElementById("theme-preview");
  const swatchBtns = document.querySelectorAll("[data-preset]");
  swatchBtns.forEach((btn) => {
    btn.addEventListener("click", () => {
      const th = presets[btn.getAttribute("data-preset")];
      if (!th || !preview) return;
      swatchBtns.forEach((b) => b.classList.toggle("is-active", b === btn));
      preview.style.setProperty("--tp-bg", th.bg);
      preview.style.setProperty("--tp-side", th.side);
      preview.style.setProperty("--tp-card", th.card);
      preview.style.setProperty("--tp-text", th.text);
      preview.style.setProperty("--tp-border", th.border);
      preview.style.setProperty("--tp-accent", th.accent);
      preview.style.setProperty("--tp-sec", th.sec);
    });
  });

  // 7. Copy checksum verification command
  const copyBtn = document.getElementById("copy-verify");
  const copyCode = document.getElementById("verify-cmd");
  if (copyBtn && copyCode) {
    copyBtn.addEventListener("click", async () => {
      try {
        await navigator.clipboard.writeText(copyCode.textContent.trim());
        const prev = copyBtn.textContent;
        copyBtn.textContent = "Copied!";
        setTimeout(() => { copyBtn.textContent = prev; }, 1600);
      } catch {}
    });
  }

  // 8. Live GitHub star count & latest release hydration
  fetch(REPO_API, { headers: { Accept: "application/vnd.github+json" } })
    .then((r) => (r.ok ? r.json() : null))
    .then((d) => {
      const el = document.getElementById("gh-stars");
      if (el && d && typeof d.stargazers_count === "number") {
        el.textContent = d.stargazers_count.toLocaleString();
      }
    })
    .catch(() => {});

  const channels = { stable: null, beta: null };
  let activeChannel = "stable";

  const applyRelease = (rel) => {
    if (!rel || !rel.tag_name) return;
    const assets = Array.isArray(rel.assets) ? rel.assets : [];
    const find = (re) => assets.find((a) => re.test(a.name));
    const setup = find(/^TiyaTube-Setup\.exe$/i) || find(/setup\.exe$/i);
    const zip = find(/windows-x64\.zip$/i);
    const arm64Setup = find(/setup-arm64\.exe$/i);
    const arm64Zip = find(/windows-arm64\.zip$/i);
    const macDmg = find(/macos.*arm64\.dmg$/i) || find(/macos.*\.dmg$/i);
    const appimage = find(/x86_64\.AppImage$/i) || find(/\.AppImage$/i);
    const deb = find(/amd64\.deb$/i) || find(/\.deb$/i);
    const rpm = find(/x86_64\.rpm$/i) || find(/\.rpm$/i);
    const tar = find(/linux.*x86_64\.tar\.gz$/i) || find(/linux.*\.tar\.gz$/i);
    const sums = find(/sha256sums\.txt$/i);
    const mb = (bytes) => `${(bytes / (1024 * 1024)).toFixed(1)} MB`;
    const bind = (attr, asset, updateText = false) => {
      if (!asset) return;
      document.querySelectorAll(`[${attr}]`).forEach((a) => {
        a.href = asset.browser_download_url;
        if (updateText) a.textContent = asset.name;
      });
    };

    bind("data-dl-setup", setup);
    bind("data-dl-zip", zip);
    bind("data-dl-arm64-setup", arm64Setup);
    bind("data-dl-arm64-zip", arm64Zip);
    bind("data-dl-macos-dmg", macDmg, true);
    bind("data-dl-appimage", appimage);
    bind("data-dl-deb", deb);
    bind("data-dl-rpm", rpm);
    bind("data-dl-tar", tar);

    const chLink = document.getElementById("channel-release-link");
    if (chLink && rel.html_url) chLink.href = rel.html_url;

    if (setup) {
      const meta = document.getElementById("setup-meta");
      if (meta && setup.size) {
        const digest = setup.digest ? ` · ${setup.digest.slice(0, 19)}…` : "";
        meta.textContent = `${setup.name} (${mb(setup.size)})${digest}`;
      }
    }
    if (zip) {
      const zmeta = document.getElementById("zip-meta");
      if (zmeta && zip.size) zmeta.textContent = `${zip.name} (${mb(zip.size)})`;
    }
    if (macDmg) {
      const mmeta = document.getElementById("macos-meta");
      if (mmeta && macDmg.size) mmeta.textContent = `macOS: ${macDmg.name} (${mb(macDmg.size)}) · Apple Silicon (.app + libmpv)`;
    }
    if (appimage) {
      const lmeta = document.getElementById("linux-meta");
      if (lmeta && appimage.size) lmeta.textContent = `${appimage.name} (${mb(appimage.size)}) · Includes bundled libmpv`;
    }
    if (sums) {
      const slink = document.getElementById("sums-link");
      if (slink) slink.href = sums.browser_download_url;
    }
  };

  const chBtns = document.querySelectorAll("[data-channel]");
  chBtns.forEach((btn) => {
    btn.addEventListener("click", () => {
      const ch = btn.getAttribute("data-channel");
      if (!ch || !channels[ch]) return;
      activeChannel = ch;
      chBtns.forEach((b) => b.classList.toggle("is-active", b === btn));
      applyRelease(channels[ch]);
    });
  });

  fetch(RELEASES_API, { headers: { Accept: "application/vnd.github+json" } })
    .then((r) => (r.ok ? r.json() : null))
    .then((list) => {
      if (!Array.isArray(list)) return;
      channels.stable = list.find((r) => !r.draft && !r.prerelease) || null;
      channels.beta = list.find((r) => !r.draft && r.prerelease) || null;

      const stableTag = document.getElementById("stable-tag");
      if (stableTag && channels.stable) stableTag.textContent = channels.stable.tag_name;
      const betaTag = document.getElementById("beta-tag");
      if (betaTag && channels.beta) betaTag.textContent = channels.beta.tag_name;
      const betaDirect = document.getElementById("beta-direct-link");
      if (betaDirect && channels.beta && channels.beta.html_url) betaDirect.href = channels.beta.html_url;

      const badge = document.getElementById("latest-tag");
      const primary = channels.stable || channels.beta;
      if (badge && primary) badge.textContent = `${primary.tag_name} · Windows, macOS & Linux`;

      const selected = channels[activeChannel] || primary;
      if (selected) applyRelease(selected);
    })
    .catch(() => {});
})();

// ---------- stylish animated custom cursor ----------
(() => {
  const finePointer = window.matchMedia && window.matchMedia("(hover: hover) and (pointer: fine)").matches;
  const reducedMotion = window.matchMedia && window.matchMedia("(prefers-reduced-motion: reduce)").matches;
  if (!finePointer || reducedMotion) return;

  const aura = document.createElement("div");
  aura.className = "tiya-cursor-aura";
  aura.setAttribute("aria-hidden", "true");

  const wrap = document.createElement("div");
  wrap.className = "tiya-cursor";
  wrap.setAttribute("aria-hidden", "true");

  const ring = document.createElement("div");
  ring.className = "tiya-cursor__ring";
  const dot = document.createElement("div");
  dot.className = "tiya-cursor__dot";

  wrap.appendChild(ring);
  wrap.appendChild(dot);
  document.body.appendChild(aura);
  document.body.appendChild(wrap);

  let mouseX = -100, mouseY = -100;
  let ringX = -100, ringY = -100;
  let auraX = -100, auraY = -100;
  let rafId = 0;
  let activated = false;

  const interactiveSelector = "a, button, summary, [role='button'], .btn, .pill, .channel-tab, input, select, textarea, label";

  function tick() {
    ringX += (mouseX - ringX) * 0.2;
    ringY += (mouseY - ringY) * 0.2;
    auraX += (mouseX - auraX) * 0.1;
    auraY += (mouseY - auraY) * 0.1;

    dot.style.transform = `translate3d(${mouseX}px, ${mouseY}px, 0)`;
    ring.style.transform = `translate3d(${ringX}px, ${ringY}px, 0)`;
    aura.style.transform = `translate3d(${auraX}px, ${auraY}px, 0)`;

    if (Math.abs(mouseX - ringX) > 0.1 || Math.abs(mouseY - ringY) > 0.1 || Math.abs(mouseX - auraX) > 0.2) {
      rafId = requestAnimationFrame(tick);
    } else {
      rafId = 0;
    }
  }

  function scheduleTick() {
    if (!rafId) rafId = requestAnimationFrame(tick);
  }

  window.addEventListener("mousemove", (e) => {
    mouseX = e.clientX;
    mouseY = e.clientY;
    if (!activated) {
      activated = true;
      ringX = mouseX; ringY = mouseY;
      auraX = mouseX; auraY = mouseY;
      document.body.classList.add("has-custom-cursor");
    }
    document.body.classList.add("cursor-visible");
    const target = e.target && e.target.closest ? e.target.closest(interactiveSelector) : null;
    document.body.classList.toggle("cursor-hover", Boolean(target));
    scheduleTick();
  }, { passive: true });

  window.addEventListener("mousedown", (e) => {
    if (!activated) return;
    document.body.classList.add("cursor-down");
    const ripple = document.createElement("div");
    ripple.className = "tiya-cursor-ripple";
    ripple.style.setProperty("--cx", `${e.clientX}px`);
    ripple.style.setProperty("--cy", `${e.clientY}px`);
    document.body.appendChild(ripple);
    ripple.addEventListener("animationend", () => ripple.remove(), { once: true });
  }, { passive: true });

  window.addEventListener("mouseup", () => {
    document.body.classList.remove("cursor-down");
  }, { passive: true });

  document.addEventListener("mouseleave", () => {
    document.body.classList.remove("cursor-visible", "cursor-hover", "cursor-down");
  });

  window.addEventListener("blur", () => {
    document.body.classList.remove("cursor-visible", "cursor-hover", "cursor-down");
  });
})();
