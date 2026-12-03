const SFX_FILES = {
  launch:  { url: "./assets/audio/send.mp3",     vol: 0.42, cooldown: 75,  jitter: 0.08 },
  capture: { url: "./assets/audio/capture.mp3",  vol: 0.55, cooldown: 90,  jitter: 0.04 },
  upgrade: { url: "./assets/audio/upgrade.mp3",  vol: 0.52, cooldown: 120, jitter: 0.03 },
  bolt:    { url: "./assets/audio/bolt.wav",     vol: 0.26, cooldown: 95,  jitter: 0.10 },
  weapon:  { url: "./assets/audio/weapon.wav",   vol: 0.56, cooldown: 140, jitter: 0.03 },
  bonus:   { url: "./assets/audio/bonus.wav",    vol: 0.56, cooldown: 150, jitter: 0.00 },
  victory: { url: "./assets/audio/victory.mp3",  vol: 0.65, cooldown: 400, jitter: 0.00 },
  defeat:  { url: "./assets/audio/defeat.mp3",   vol: 0.58, cooldown: 400, jitter: 0.00 },
  select:  { url: "./assets/audio/click.wav",    vol: 0.36, cooldown: 45,  jitter: 0.06 },
  fight:   { url: "./assets/audio/splat.wav",    vol: 0.28, cooldown: 115, jitter: 0.12 },
  jingle:  { url: "./assets/audio/jingle.ogg",   vol: 0.45, cooldown: 300, jitter: 0.00 }
};

export class AudioManager {
  constructor(save) {
    this.save = save;
    this.ctx = null;
    this.master = null;
    this.buffers = new Map();
    this.loadingStarted = false;
    this.lastPlayed = new Map();
    this.musicTimer = null;
  }

  ensureContext() {
    if (!this.ctx) {
      const Ctx = window.AudioContext || window.webkitAudioContext;
      if (!Ctx) return null;
      this.ctx = new Ctx();
      this.master = this.ctx.createGain();
      this.master.gain.value = 0.85;
      this.master.connect(this.ctx.destination);
    }
    if (this.ctx.state === "suspended") {
      this.ctx.resume().catch(() => {});
    }
    if (!this.loadingStarted) {
      this.loadingStarted = true;
      this.preloadAll();
    }
    return this.ctx;
  }

  async preloadAll() {
    if (!this.ctx) return;
    await Promise.all(
      Object.entries(SFX_FILES).map(async ([key, cfg]) => {
        try {
          const res = await fetch(cfg.url);
          if (!res.ok) return;
          const arr = await res.arrayBuffer();
          const buf = await this.ctx.decodeAudioData(arr);
          this.buffers.set(key, buf);
        } catch (_) {}
      })
    );
  }

  playToneFallback(freq, dur, type = "sine", vol = 0.07, slide = 1.0) {
    const ctx = this.ensureContext();
    if (!ctx || !this.master) return;
    const t0 = ctx.currentTime;
    const osc = ctx.createOscillator();
    const g = ctx.createGain();
    osc.type = type;
    osc.frequency.setValueAtTime(freq, t0);
    if (slide !== 1.0) {
      osc.frequency.exponentialRampToValueAtTime(Math.max(40, freq * slide), t0 + dur);
    }
    g.gain.setValueAtTime(vol, t0);
    g.gain.exponentialRampToValueAtTime(0.001, t0 + dur);
    osc.connect(g);
    g.connect(this.master);
    osc.start(t0);
    osc.stop(t0 + dur);
  }

  playClip(key) {
    if (!this.save.sound) return;
    const cfg = SFX_FILES[key];
    if (!cfg) return;
    const now = performance.now();
    const prev = this.lastPlayed.get(key) || 0;
    if (now - prev < cfg.cooldown) return;
    this.lastPlayed.set(key, now);

    const ctx = this.ensureContext();
    if (!ctx || !this.master) return;
    const buf = this.buffers.get(key);
    if (!buf) {
      if (key === "select") this.playToneFallback(520, 0.05, "sine", 0.05, 1.15);
      else if (key === "launch") this.playToneFallback(320, 0.10, "sine", 0.07, 1.45);
      else if (key === "capture") this.playToneFallback(480, 0.14, "triangle", 0.08, 1.25);
      return;
    }

    const src = ctx.createBufferSource();
    src.buffer = buf;
    if (cfg.jitter > 0) {
      src.playbackRate.value = 1.0 + (Math.random() * 2 - 1) * cfg.jitter;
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
    this.playClip("jingle");
  }

  handleSoundEvents(mask) {
    if (!mask || !this.save.sound) return;
    if (mask & (1 << 8)) this.playClip("select");
    if (mask & (1 << 0)) this.playClip("launch");
    if (mask & (1 << 1)) this.playClip("capture");
    if (mask & (1 << 2)) this.playClip("upgrade");
    if (mask & (1 << 3)) this.playClip("bolt");
    if (mask & (1 << 4)) this.playClip("weapon");
    if (mask & (1 << 5)) this.playClip("bonus");
    if (mask & (1 << 9)) this.playClip("fight");
    if (mask & (1 << 6)) this.playClip("victory");
    if (mask & (1 << 7)) this.playClip("defeat");
  }

  updateMusicLoop() {
    if (this.musicTimer) {
      clearInterval(this.musicTimer);
      this.musicTimer = null;
    }
    if (!this.save.music) return;

    // Gentle ocean reef chord progression (C5-E5-G5-B5 -> A4-C5-E5-G5 -> F4-A4-C5-E5 -> G4-B4-D5-F5)
    const motif = [
      261.63, 329.63, 392.00, 493.88,
      220.00, 261.63, 329.63, 392.00,
      174.61, 220.00, 261.63, 329.63,
      196.00, 246.94, 293.66, 392.00
    ];
    let step = 0;
    this.musicTimer = setInterval(() => {
      if (!this.save.music) return;
      const ctx = this.ensureContext();
      if (!ctx || !this.master) return;
      const t0 = ctx.currentTime;
      const freq = motif[step % motif.length];

      const osc = ctx.createOscillator();
      const sub = ctx.createOscillator();
      const filter = ctx.createBiquadFilter();
      const g = ctx.createGain();

      osc.type = "sine";
      osc.frequency.setValueAtTime(freq, t0);
      sub.type = "triangle";
      sub.frequency.setValueAtTime(freq * 0.5, t0);

      filter.type = "lowpass";
      filter.frequency.setValueAtTime(900, t0);

      g.gain.setValueAtTime(0.001, t0);
      g.gain.linearRampToValueAtTime(0.024, t0 + 0.08);
      g.gain.exponentialRampToValueAtTime(0.0008, t0 + 0.95);

      osc.connect(filter);
      sub.connect(filter);
      filter.connect(g);
      g.connect(this.master);

      osc.start(t0);
      sub.start(t0);
      osc.stop(t0 + 1.0);
      sub.stop(t0 + 1.0);
      step++;
    }, 680);
  }
}
