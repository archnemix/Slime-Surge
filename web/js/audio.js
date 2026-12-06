const SFX_POOLS = {
  select:  { urls: ["./assets/audio/click_1.wav", "./assets/audio/click_2.wav", "./assets/audio/pop.wav"], vol: 0.34, cooldown: 45, jitter: 0.08 },
  launch:  { urls: ["./assets/audio/slime_1.ogg", "./assets/audio/slime_2.ogg", "./assets/audio/slime_3.ogg", "./assets/audio/slime_step.ogg"], vol: 0.44, cooldown: 75, jitter: 0.08 },
  fight:   { urls: ["./assets/audio/splat_1.wav", "./assets/audio/splat_2.wav", "./assets/audio/slime_squish.wav"], vol: 0.34, cooldown: 110, jitter: 0.12 },
  capture: { urls: ["./assets/audio/capture.wav"], vol: 0.56, cooldown: 95, jitter: 0.05 },
  upgrade: { urls: ["./assets/audio/upgrade.wav"], vol: 0.46, cooldown: 120, jitter: 0.03 },
  bolt:    { urls: ["./assets/audio/bolt.wav"], vol: 0.28, cooldown: 95, jitter: 0.10 },
  weapon:  { urls: ["./assets/audio/weapon_bio.wav"], vol: 0.55, cooldown: 140, jitter: 0.03 },
  freeze:  { urls: ["./assets/audio/weapon_ice.wav"], vol: 0.56, cooldown: 140, jitter: 0.03 },
  cancel:  { urls: ["./assets/audio/pop.wav"], vol: 0.42, cooldown: 80, jitter: 0.06 },
  bonus:   { urls: ["./assets/audio/bonus.wav"], vol: 0.54, cooldown: 150, jitter: 0.00 },
  victory: { urls: ["./assets/audio/victory.mp3"], vol: 0.62, cooldown: 400, jitter: 0.00 },
  defeat:  { urls: ["./assets/audio/defeat.ogg"], vol: 0.54, cooldown: 400, jitter: 0.00 }
};

const BGM_URL = "./assets/audio/bgm_reef.ogg";

export class AudioManager {
  constructor(save) {
    this.save = save;
    this.ctx = null;
    this.master = null;
    this.rawCache = new Map();
    this.buffers = new Map();
    this.bgmBuffer = null;
    this.bgmSource = null;
    this.bgmGain = null;
    this.decodingStarted = false;
    this.lastPlayed = new Map();
    this.prefetchAll();
  }

  prefetchAll() {
    const allUrls = new Set([BGM_URL]);
    for (const cfg of Object.values(SFX_POOLS)) {
      for (const u of cfg.urls) allUrls.add(u);
    }
    for (const url of allUrls) {
      fetch(url)
        .then((res) => (res.ok ? res.arrayBuffer() : null))
        .then((arr) => {
          if (arr) {
            this.rawCache.set(url, arr);
            if (this.ctx) this.decodeUrl(url, arr);
          }
        })
        .catch(() => {});
    }
  }

  async decodeUrl(url, arr) {
    if (!this.ctx) return;
    if (url === BGM_URL) {
      if (this.bgmBuffer) return;
      try {
        this.bgmBuffer = await this.ctx.decodeAudioData(arr.slice(0));
        if (this.save.music) this.updateMusicLoop();
      } catch (_) {}
      return;
    }
    if (this.buffers.has(url)) return;
    try {
      const buf = await this.ctx.decodeAudioData(arr.slice(0));
      this.buffers.set(url, buf);
    } catch (_) {}
  }

  ensureContext() {
    if (!this.ctx) {
      const Ctx = window.AudioContext || window.webkitAudioContext;
      if (!Ctx) return null;
      this.ctx = new Ctx();
      this.master = this.ctx.createGain();
      this.master.gain.value = 0.88;
      this.master.connect(this.ctx.destination);
    }
    if (this.ctx.state === "suspended") {
      this.ctx.resume().catch(() => {});
    }
    if (!this.decodingStarted) {
      this.decodingStarted = true;
      for (const [url, arr] of this.rawCache.entries()) {
        this.decodeUrl(url, arr);
      }
      this.decodeMissingUrls();
    }
    return this.ctx;
  }

  async decodeMissingUrls() {
    if (!this.ctx) return;
    const allUrls = new Set([BGM_URL]);
    for (const cfg of Object.values(SFX_POOLS)) {
      for (const u of cfg.urls) allUrls.add(u);
    }
    await Promise.all(
      [...allUrls].map(async (url) => {
        if (url === BGM_URL && this.bgmBuffer) return;
        if (url !== BGM_URL && this.buffers.has(url)) return;
        try {
          let arr = this.rawCache.get(url);
          if (!arr) {
            const res = await fetch(url);
            if (!res.ok) return;
            arr = await res.arrayBuffer();
            this.rawCache.set(url, arr);
          }
          await this.decodeUrl(url, arr);
        } catch (_) {}
      })
    );
  }

  playClip(key, opts) {
    if (!this.save.sound) return;
    const cfg = SFX_POOLS[key];
    if (!cfg) return;
    // `opts.pitch` shifts playback rate. Used by the capture chain so a run climbs in
    // pitch instead of replaying an identical pop; the sample still does the timbre.
    const pitch = opts && opts.pitch ? opts.pitch : 1.0;
    const now = performance.now();
    const prev = this.lastPlayed.get(key) || 0;
    if (now - prev < cfg.cooldown) return;
    this.lastPlayed.set(key, now);

    const ctx = this.ensureContext();
    if (!ctx || !this.master) return;

    const ready = cfg.urls.map((u) => this.buffers.get(u)).filter(Boolean);
    if (ready.length === 0) return;

    const buf = ready[Math.floor(Math.random() * ready.length)];
    const src = ctx.createBufferSource();
    src.buffer = buf;
    if (cfg.jitter > 0) {
      src.playbackRate.value = (1.0 + (Math.random() * 2 - 1) * cfg.jitter) * pitch;
    } else {
      src.playbackRate.value = pitch;
    }
    const gain = ctx.createGain();
    gain.gain.value = cfg.vol;
    src.connect(gain);
    gain.connect(this.master);
    src.start();
  }

  playUiClick() {
    this.playClip("select");
  }

  playJingle() {
    this.playClip("victory");
  }

  /** Cache the chain pitch from the sim so handleSoundEvents stays allocation-free. */
  syncChain(count) {
    const c = Math.min(7, Math.max(0, count | 0));
    // 0 -> 1.0, 7 -> 1.5 (a perfect fifth).
    this.chainPitch = 1.0 + (c / 7) * 0.5;
  }

  handleSoundEvents(mask) {
    if (!mask || !this.save.sound) return;
    if (mask & (1 << 8)) this.playClip("select");
    if (mask & (1 << 0)) this.playClip("launch");
    if (mask & (1 << 1)) {
      // Chain: climb up to a fifth above the base pop and stop there, so a long run
      // stays musical instead of turning into a siren.
      const chain = (this.chainPitch || 1.0);
      this.playClip("capture", { pitch: chain });
    }
    if (mask & (1 << 2)) this.playClip("upgrade");
    if (mask & (1 << 3)) this.playClip("bolt");
    if (mask & (1 << 11)) this.playClip("freeze");
    else if (mask & (1 << 4)) this.playClip("weapon");
    if (mask & (1 << 10)) this.playClip("cancel");
    if (mask & (1 << 5)) this.playClip("bonus");
    if (mask & (1 << 9)) this.playClip("fight");
    if (mask & (1 << 6)) this.playClip("victory");
    if (mask & (1 << 7)) this.playClip("defeat");
  }

  updateMusicLoop() {
    if (this.bgmSource) {
      try { this.bgmSource.stop(); } catch (_) {}
      this.bgmSource.disconnect();
      this.bgmSource = null;
    }
    if (!this.save.music) return;

    const ctx = this.ensureContext();
    if (!ctx || !this.master || !this.bgmBuffer) return;

    const src = ctx.createBufferSource();
    src.buffer = this.bgmBuffer;
    src.loop = true;
    if (!this.bgmGain) {
      this.bgmGain = ctx.createGain();
      this.bgmGain.gain.value = 0.18;
      this.bgmGain.connect(this.master);
    }
    src.connect(this.bgmGain);
    src.start(0);
    this.bgmSource = src;
  }
}
