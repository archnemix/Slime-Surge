import { CHAPTERS, THUMB_H, THUMB_W } from "./constants.js";
import { persistSave } from "./storage.js";

export function renderLevelGrid({ save, api, currentChapter, audio, onLaunchLevel }) {
  const lsScreen = document.getElementById("screen-levels");
  for (let c = 0; c < 5; c++) {
    lsScreen.classList.toggle(`ch-${c}`, c === currentChapter);
  }
  const chNote = document.getElementById("ls-chapter-note");
  if (chNote && CHAPTERS[currentChapter]) {
    chNote.textContent = CHAPTERS[currentChapter].biome;
  }

  const grid = document.getElementById("level-grid");
  grid.innerHTML = "";
  let totalStars = 0;
  for (let i = 1; i <= 75; i++) {
    totalStars += save.stars[i] || 0;
  }
  document.getElementById("stars-total").innerHTML = `&#9733; ${totalStars} / 225`;
  document.getElementById("skips-total").textContent = `Skips: ${save.skipsLeft}`;

  const start = currentChapter * 15 + 1;
  for (let i = 0; i < 15; i++) {
    const n = start + i;
    const isUnlocked = save.unlockAll || n <= save.unlocked || Boolean(save.skipped[n]);
    const earned = save.stars[n] || 0;
    const isFrontier = isUnlocked && n === save.unlocked && earned === 0;
    const card = document.createElement("div");
    card.className =
      "lvl-card" +
      (isUnlocked ? "" : " locked") +
      (isFrontier ? " frontier" : "") +
      (earned === 3 ? " perfect" : "");
    card.style.animationDelay = `${i * 18}ms`;

    const tc = document.createElement("canvas");
    tc.width = THUMB_W;
    tc.height = THUMB_H;
    const tctx = tc.getContext("2d", { alpha: false });
    const imgData = tctx.createImageData(THUMB_W, THUMB_H);
    const ptr = api.wasm_render_thumb(n, THUMB_W, THUMB_H);
    imgData.data.set(new Uint8ClampedArray(api.memory.buffer, ptr, THUMB_W * THUMB_H * 4));
    tctx.putImageData(imgData, 0, 0);
    card.appendChild(tc);

    const num = document.createElement("div");
    num.className = "lvl-num";
    num.textContent = n;
    card.appendChild(num);

    if (n === 45 || n === 75) {
      const b = document.createElement("div");
      b.className = "lvl-boss-tag";
      b.textContent = "BOSS";
      card.appendChild(b);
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

    card.addEventListener("click", () => {
      audio.ensureContext();
      if (!isUnlocked) {
        if (
          n !== 45 &&
          n !== 75 &&
          save.skipsLeft > 0 &&
          confirm(`Skip to Level ${n}? (${save.skipsLeft} skips remaining)`)
        ) {
          save.skipsLeft--;
          save.skipped[n] = true;
          save.unlocked = Math.max(save.unlocked, n);
          persistSave(save);
        } else {
          return;
        }
      }
      audio.playUiClick();
      onLaunchLevel(n);
    });
    grid.appendChild(card);
  }
}
