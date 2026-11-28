// ==UserScript==
// @name         TiyaTube: open in app
// @namespace    https://github.com/jcksprwx/TiyaTube
// @version      1.0.1
// @description  Adds an "Open in TiyaTube" button to YouTube, so videos, Shorts, channels and playlists open in the TiyaTube desktop app (no ads, SponsorBlock, DeArrow, Return YouTube Dislike) and continue from where you were.
// @author       Rituraj (TiyaTube)
// @match        *://*.youtube.com/*
// @match        *://youtube.com/*
// @match        *://*.youtu.be/*
// @match        *://youtu.be/*
// @icon         https://raw.githubusercontent.com/jcksprwx/TiyaTube/main/assets/logo.png
// @homepageURL  https://github.com/jcksprwx/TiyaTube
// @supportURL   https://github.com/Avaneesh-Inamdar/Stream-Tube-Desktop/issues
// @downloadURL  https://raw.githubusercontent.com/Avaneesh-Inamdar/Stream-Tube-Desktop/main/userscript/tiyatube.user.js
// @updateURL    https://raw.githubusercontent.com/Avaneesh-Inamdar/Stream-Tube-Desktop/main/userscript/tiyatube.user.js
// @grant        GM_getValue
// @grant        GM_setValue
// @grant        GM_registerMenuCommand
// @run-at       document-idle
// @license      MIT
// ==/UserScript==

// TiyaTube registers the tiyatube:// link scheme when it is installed (or the
// first time the portable zip runs), so nothing extra is needed after installing
// this script with Tampermonkey or Violentmonkey.

(() => {
  const BUTTON_ID = "tiyatube-open";
  const isMobile = location.hostname === "m.youtube.com";
  let lastAutoUrl = "";

  /** The YouTube page this tab shows, if TiyaTube can open it. */
  function pageUrl() {
    const p = location.pathname;
    if (
      p === "/watch" ||
      p === "/playlist" ||
      p.startsWith("/shorts/") ||
      p.startsWith("/live/") ||
      p.startsWith("/@") ||
      p.startsWith("/channel/") ||
      p.startsWith("/c/") ||
      p.startsWith("/user/")
    ) {
      return location.href;
    }
  }

  /** The link TiyaTube opens: the page's URL, with the current position for videos. */
  function appLink() {
    const raw = pageUrl();
    if (!raw) return null;
    const url = new URL(raw);
    const v = document.querySelector("video");
    if (v && v.currentTime >= 1 && (url.pathname === "/watch" || url.pathname.startsWith("/shorts/"))) {
      url.searchParams.set("t", Math.floor(v.currentTime) + "s");
    }
    return "tiyatube://open?url=" + encodeURIComponent(url.href);
  }

  function openInApp() {
    const link = appLink();
    if (!link) return;
    document.querySelector("video")?.pause();
    location.href = link;
  }

  function makeButton() {
    const b = document.createElement("button");
    b.id = BUTTON_ID;
    b.type = "button";
    // YouTube removes strings containing "open" or similar in some templates? No, plain DOM is fine; avoid innerHTML for Trusted Types.
    b.title = "Open in TiyaTube";
    b.setAttribute("aria-label", "Open in TiyaTube");
    Object.assign(b.style, {
      display: "inline-flex",
      alignItems: "center",
      gap: "6px",
      height: "36px",
      padding: "0 14px",
      marginLeft: "8px",
      border: "none",
      borderRadius: "18px",
      background: "linear-gradient(135deg, #ff0033, #7a3cf5)",
      color: "#fff",
      fontFamily: "inherit",
      fontSize: "13px",
      fontWeight: "600",
      cursor: "pointer",
      whiteSpace: "nowrap",
      flexShrink: "0",
    });
    const label = document.createElement("span");
    label.textContent = "Open in TiyaTube";
    b.appendChild(label);
    b.addEventListener("click", (e) => {
      e.preventDefault();
      e.stopPropagation();
      openInApp();
    });
    return b;
  }

  /** Places the button where it sits cleanly on desktop and mobile pages. */
  function mountTarget() {
    if (isMobile) {
      return document.querySelector(".slim-video-action-bar-actions, ytm-slim-owner-renderer");
    }
    if (location.pathname === "/watch") {
      return document.querySelector("#above-the-fold #top-level-buttons-computed, ytd-watch-metadata #top-level-buttons-computed");
    }
    if (location.pathname.startsWith("/shorts/")) {
      return document.querySelector("ytd-reel-player-overlay-renderer #actions");
    }
    return document.querySelector("#page-header yt-flexible-actions-view-model, #channel-header-container #buttons");
  }

  function sync() {
    const existing = document.getElementById(BUTTON_ID);
    const hide = typeof GM_getValue === "function" && GM_getValue("hideButton", false);
    const show = !hide && Boolean(pageUrl());

    if (!show) {
      existing?.remove();
    } else if (!existing) {
      const target = mountTarget();
      if (target) target.appendChild(makeButton());
    }

    // "Always open videos in app": fires once per URL when navigating to a watch page or Short.
    const auto = typeof GM_getValue === "function" && GM_getValue("autoOpen", false);
    const isVideo = location.pathname === "/watch" || location.pathname.startsWith("/shorts/");
    if (auto && isVideo && location.href !== lastAutoUrl) {
      lastAutoUrl = location.href;
      openInApp();
    } else if (!isVideo) {
      lastAutoUrl = "";
    }
  }

  // Alt+S opens the current page from anywhere on YouTube.
  document.addEventListener("keydown", (e) => {
    if (!e.altKey || e.ctrlKey || e.metaKey || e.shiftKey || e.key.toLowerCase() !== "s") return;
    if (e.target && /^(INPUT|TEXTAREA)$/.test(e.target.tagName)) return;
    if (pageUrl()) {
      e.preventDefault();
      openInApp();
    }
  });

  if (typeof GM_registerMenuCommand === "function") {
    const toggle = (key, onMsg, offMsg) => {
      const next = !GM_getValue(key, false);
      GM_setValue(key, next);
      sync();
      alert(next ? onMsg : offMsg);
    };
    GM_registerMenuCommand("Open this page in TiyaTube", openInApp);
    GM_registerMenuCommand("Always open videos in TiyaTube (on/off)", () =>
      toggle("autoOpen", "Videos now open in TiyaTube by themselves.", "Videos stay in the browser again."));
    GM_registerMenuCommand("Show/hide the button", () =>
      toggle("hideButton", "The button is hidden. Use this menu to open pages in TiyaTube.", "The button is back."));
  }

  // YouTube is a single-page app: navigation swaps the DOM without a page load.
  document.addEventListener("yt-navigate-finish", sync);
  window.addEventListener("popstate", sync);
  new MutationObserver(() => {
    if (!document.getElementById(BUTTON_ID) && pageUrl()) sync();
  }).observe(document.documentElement, { childList: true, subtree: true });

  sync();
})();
