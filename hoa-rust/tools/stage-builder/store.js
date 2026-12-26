// Keeping work safe: the open stage is written down after every change, and
// saved stages go to the page's own storage, with this browser as a backup.

const DRAFT = 'hoa.stage-builder.draft', LIB = 'hoa.stage-builder.saved';

const read = k => { try { return JSON.parse(localStorage.getItem(k)); } catch { return null; } };
const write = (k, v) => { try { localStorage.setItem(k, JSON.stringify(v)); return true; } catch { return false; } };

export class Store {
  constructor(onList) {
    this.onList = onList;
    this.local = read(LIB) || {};
    this.remote = null;
    this.db = null;
    this.queue = Promise.resolve();
    this.draftTimer = 0;
  }

  /** Connects to the page's storage; everything works without it. */
  async connect() {
    try { this.db = await window.claude?.use?.('db') ?? null; } catch { this.db = null; }
    if (!this.db) return false;
    this.db.collection('stages').onSnapshot(s => {
      this.remote = Object.fromEntries(s.docs.map(d => [d.id, d.data()]));
      if (!s.metadata.fromCache) {
        // Deleted from another browser: drop this browser's copy too.
        for (const k of Object.keys(this.local)) if (this.local[k].synced && !this.remote[k]) delete this.local[k];
        write(LIB, this.local);
      }
      this.onList();
    }, () => { this.db = null; this.onList(); });
    return true;
  }

  /** Saved stages, newest first. */
  list() {
    const all = { ...this.local };
    for (const [k, v] of Object.entries(this.remote || {})) {
      if (!all[k] || String(v.updated) >= String(all[k].updated)) all[k] = v;
    }
    return Object.entries(all).map(([key, v]) => ({ key, ...v }))
      .filter(v => typeof v.json === 'string').sort((a, b) => String(b.updated).localeCompare(String(a.updated)));
  }

  /** Resolves to 'page', 'browser' or 'none': where the stage is now kept. */
  async save(key, name, theme, json) {
    const rec = { name, theme, json, updated: new Date().toISOString() };
    this.local[key] = rec;
    const here = write(LIB, this.local);
    this.onList();
    if (this.db && await this.put(`stages/${key}`, rec)) {
      this.local[key] = { ...rec, synced: true }; write(LIB, this.local);
      return 'page';
    }
    return here ? 'browser' : 'none';
  }

  async remove(key) {
    delete this.local[key];
    if (this.remote) delete this.remote[key];
    write(LIB, this.local);
    this.onList();
    if (this.db) { try { await this.db.doc(`stages/${key}`).delete(); } catch { return false; } }
    return true;
  }

  put(path, rec) {
    const job = this.queue.then(async () => {
      for (let n = 0; n < 2; n++) {
        try { await this.db.doc(path).set(rec); return true; } catch (e) {
          if (e?.code !== 'unavailable') return false;
          await new Promise(r => setTimeout(r, 600 + Math.random() * 600));
        }
      }
      return false;
    });
    this.queue = job;
    return job;
  }

  draft() { return read(DRAFT); }

  async remoteDraft() {
    if (!this.db) return null;
    try { const s = await this.db.doc('drafts/open').get(); return s.exists ? s.data() : null; } catch { return null; }
  }

  /** Writes the open stage down now, and to the page's storage after a pause. */
  keep(d) {
    const ok = write(DRAFT, d);
    clearTimeout(this.draftTimer);
    this.draftTimer = setTimeout(() => { if (this.db) this.put('drafts/open', { ...d }); }, 2500);
    return ok;
  }
}
