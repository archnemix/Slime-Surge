import {
  DEMO_ITEMS,
  PLAYABLE_CHAPTERS,
  PLAYABLE_LEVELS,
  THUMB_H,
  THUMB_W,
  playableNumberFor
} from "./constants.js";
import { persistSave } from "./storage.js";

function renderThumbCanvas(api, lvl) {
  const tc = document.createElement("canvas");
  tc.width = THUMB_W;
  tc.height = THUMB_H;
  const tctx = tc.getContext("2d", { alpha: false });
  const imgData = tctx.createImageData(THUMB_W, THUMB_H);
  const ptr = api.wasm_render_thumb(lvl, THUMB_W, THUMB_H);
  imgData.data.set(new Uint8ClampedArray(api.memory.buffer, ptr, THUMB_W * THUMB_H * 4));
  tctx.putImageData(imgData, 0, 0);
  return tc;
}

export function renderLevelGrid({ save, api, currentView, audio, onLaunchLevel, onLaunchSandbox }) {
  const lsScreen = document.getElementById("screen-levels");
  const isDemoView = currentView === "demo";
  const chIdx = isDemoView ? 0 : Number(currentView);
  for (let c = 0; c < 5; c++) {
    lsScreen.classList.toggle(`ch-${c}`, c === chIdx);
  }

  const chNote = document.getElementById("ls-chapter-note");
  const unlockBtn = document.getElementById("btn-unlock-all");
  if (isDemoView) {
    if (chNote) chNote.textContent = "Interactive Tutorials & Visual Sandboxes (Separate from Playable Campaign)";
    if (unlockBtn) unlockBtn.style.display = "none";
  } else {
    if (chNote && PLAYABLE_CHAPTERS[chIdx]) chNote.textContent = PLAYABLE_CHAPTERS[chIdx].biome;
    if (unlockBtn) {
      unlockBtn.style.display = "";
      unlockBtn.classList.toggle("on", Boolean(save.unlockAll));
      unlockBtn.textContent = save.unlockAll ? "All 69 Unlocked" : "Unlock All 69";
    }
  }

  const grid = document.getElementById("level-grid");
  grid.innerHTML = "";
  grid.classList.toggle("demo-grid", isDemoView);

  let totalStars = 0;
  for (const n of PLAYABLE_LEVELS) {
    totalStars += save.stars[n] || 0;
  }
  document.getElementById("stars-total").innerHTML = `&#9733; ${totalStars} / ${PLAYABLE_LEVELS.length * 3}`;
  document.getElementById("skips-total").textContent = `Skips: ${save.skipsLeft}`;

  if (isDemoView) {
    DEMO_ITEMS.forEach((item, idx) => {
      const card = document.createElement("div");
      card.className = "lvl-card demo-card";
      card.style.animationDelay = `${idx * 22}ms`;

      const previewLvl = item.kind === "level" ? item.lvl : (item.mode === 1 ? 14 : 45);
      card.appendChild(renderThumbCanvas(api, previewLvl));

      const badge = document.createElement("div");
      badge.className = "lvl-num demo-tag";
      badge.textContent = item.kind === "level" ? "TUTORIAL DEMO" : "SANDBOX DEMO";
      card.appendChild(badge);

      const foot = document.createElement("div");
      foot.className = "lvl-stars demo-foot";
      const earned = item.kind === "level" ? save.stars[item.lvl] || 0 : 0;
      const starsMini =
        item.kind === "level" && earned > 0 ? ` <span class="star-on">${"★".repeat(earned)}</span>` : "";
      foot.innerHTML = `<span class="demo-title">${item.title}${starsMini}</span><span class="demo-sub">${item.desc}</span>`;
      card.appendChild(foot);

      const hact = document.createElement("div");
      hact.className = "lvl-hover-act";
      hact.textContent = item.kind === "level" ? "LAUNCH DEMO" : "OPEN SANDBOX";
      card.appendChild(hact);

      card.addEventListener("click", () => {
        audio.ensureContext();
        audio.playUiClick();
        if (item.kind === "level") onLaunchLevel(item.lvl);
        else onLaunchSandbox(item.mode);
      });
      grid.appendChild(card);
    });
    return;
  }

  const ch = PLAYABLE_CHAPTERS[chIdx];
  ch.levels.forEach((n, i) => {
    const battleNum = playableNumberFor(n);
    const isUnlocked = save.unlockAll || battleNum <= save.unlockedPlayable || Boolean(save.skipped[n]);
    const earned = save.stars[n] || 0;
    const isFrontier = isUnlocked && battleNum === save.unlockedPlayable && earned === 0;

    const card = document.createElement("div");
    card.className =
      "lvl-card" +
      (isUnlocked ? "" : " locked") +
      (isFrontier ? " frontier" : "") +
      (earned === 3 ? " perfect" : "");
    card.style.animationDelay = `${i * 18}ms`;

    card.appendChild(renderThumbCanvas(api, n));

    const num = document.createElement("div");
    num.className = "lvl-num";
    num.textContent = `#${battleNum}`;
    card.appendChild(num);

    const meta = typeof api.wasm_level_meta === "function" ? api.wasm_level_meta(n) : 0;
    const isBoss = (meta & 32) !== 0 || n === 45 || n === 75;
    if (isBoss) {
      const b = document.createElement("div");
      b.className = "lvl-boss-tag";
      b.textContent = "BOSS";
      card.appendChild(b);
    }
    if (meta & 31) {
      const pips = document.createElement("div");
      pips.className = "lvl-meta-pips" + (isBoss ? " with-boss" : "");
      if (meta & 1) pips.innerHTML += '<span class="lvl-pip red" title="Red Tribe"></span>';
      if (meta & 2) pips.innerHTML += '<span class="lvl-pip green" title="Green Tribe"></span>';
      if (meta & 4) pips.innerHTML += '<span class="lvl-pip orange" title="Amber Tribe"></span>';
      if (meta & 8) pips.innerHTML += '<span class="lvl-pip black" title="Obsidian Tribe"></span>';
      if (meta & 16) pips.innerHTML += '<span class="lvl-wall-dot" title="Slime Barriers">&#9645;</span>';
      card.appendChild(pips);
    }

    const starsRow = document.createElement("div");
    starsRow.className = "lvl-stars";
    if (!isUnlocked) {
      starsRow.innerHTML =
        `<span style="font-size:11px;color:#8aa4b8;font-weight:800;">&#128274; LOCKED</span>`;
    } else {
      for (let s = 1; s <= 3; s++) {
        const sp = document.createElement("span");
        sp.className = s <= earned ? "star-on" : "star-off";
        sp.innerHTML = "&#9733;";
        starsRow.appendChild(sp);
      }
    }
    card.appendChild(starsRow);

    const hact = document.createElement("div");
    hact.className = "lvl-hover-act";
    if (!isUnlocked) {
      hact.textContent = "BEAT PREVIOUS MAP";
    } else if (save.scores[n] > 0) {
      hact.textContent = `REPLAY · BEST ${save.scores[n]}`;
    } else {
      hact.textContent = "PLAY BATTLE";
    }
    card.appendChild(hact);

    card.addEventListener("click", () => {
      audio.ensureContext();
      if (!isUnlocked) {
        if (
          n !== 45 &&
          n !== 75 &&
          save.skipsLeft > 0 &&
          confirm(`Skip to Battle #${battleNum}? (${save.skipsLeft} skips remaining)`)
        ) {
          save.skipsLeft--;
          save.skipped[n] = true;
          save.unlockedPlayable = Math.max(save.unlockedPlayable, battleNum);
          persistSave(save);
        } else {
          return;
        }
      }
      audio.playUiClick();
      onLaunchLevel(n);
    });
    grid.appendChild(card);
  });
}
