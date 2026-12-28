// Talks to the Rust core: through Tauri in the app, over local HTTP in the dev server.
const tauri = window.__TAURI__;
const isIOS = /iPhone|iPad/.test(navigator.userAgent) || (navigator.platform === 'MacIntel' && navigator.maxTouchPoints > 1);
const isAndroid = /Android/.test(navigator.userAgent);

async function call(cmd, args = {}) {
  if (tauri) return tauri.core.invoke('core', { cmd, args });
  const r = await (await fetch('/cmd/' + cmd, { method: 'POST', body: JSON.stringify(args) })).json();
  if ('err' in r) throw r.err;
  return r.ok;
}
function listen(fn) {
  if (tauri) tauri.event.listen('wren', e => fn(e.payload.event, e.payload.payload));
  else new EventSource('/events').onmessage = e => { const m = JSON.parse(e.data); fn(m.event, m.payload); };
}
const native = (cmd, args) => tauri && isAndroid ? tauri.core.invoke('plugin:wren|' + cmd, args) : Promise.resolve(null);

const pictures = new Map();
async function pictureBlob(file) {
  if (!pictures.has(file)) {
    const bin = atob(await call('image', { file }));
    const b = Uint8Array.from(bin, c => c.charCodeAt(0));
    const blob = new Blob([b], { type: 'image/png' });
    pictures.set(file, { blob, url: URL.createObjectURL(blob) });
    if (pictures.size > 40) { const [k, v] = pictures.entries().next().value; URL.revokeObjectURL(v.url); pictures.delete(k); }
  }
  return pictures.get(file);
}
const MIME = { image: 'image/png', pdf: 'application/pdf', video: 'video/mp4', slides: 'application/vnd.openxmlformats-officedocument.presentationml.presentation' };
const films = new Map();
async function filmUrl(file) {
  if (!films.has(file)) films.set(file, URL.createObjectURL(await fileBlob(file, 'video')));
  return films.get(file);
}
/** A notes page is a picture kept with the documents. */
async function pageUrl(file) {
  const bin = atob(await call('file', { file }));
  return URL.createObjectURL(new Blob([Uint8Array.from(bin, c => c.charCodeAt(0))], { type: 'image/png' }));
}
async function fileBlob(file, kind) {
  if (kind === 'image') return (await pictureBlob(file)).blob;
  const bin = atob(await call('file', { file }));
  return new Blob([Uint8Array.from(bin, c => c.charCodeAt(0))], { type: MIME[kind] });
}
async function saveFile(file, kind) {
  if (tauri && isAndroid) { await native('save_file', { file, kind }); return kind === 'image' || kind === 'video' ? 'Saved to your gallery' : 'Saved to Downloads'; }
  if (isIOS) { await shareFile(file, kind); return ''; } // the share sheet can save
  const a = Object.assign(document.createElement('a'), { href: URL.createObjectURL(await fileBlob(file, kind)), download: 'wren-' + file });
  a.click();
  return 'Saved';
}
async function shareFile(file, kind) {
  if (tauri && isAndroid) return native('share_file', { file, kind });
  const f = new File([await fileBlob(file, kind)], kind === 'image' ? 'wren.png' : file.replace(/^\d+-/, ''), { type: MIME[kind] });
  if (navigator.canShare?.({ files: [f] })) return navigator.share({ files: [f] }).catch(() => {});
  throw 'Sharing isn’t available here.';
}
async function openDoc(file, kind) {
  if (tauri && isAndroid) return native('open_file', { file, kind });
  if (isIOS) return shareFile(file, kind);
  if (kind === 'slides') return saveFile(file, kind);
  window.open(URL.createObjectURL(await fileBlob(file, kind)), '_blank');
}
function openLink(url) {
  if (tauri) return tauri.core.invoke('plugin:opener|open_url', { url });
  window.open(url, '_blank', 'noopener');
}
async function copyText(t) {
  try { await navigator.clipboard.writeText(t); }
  catch {
    const a = Object.assign(document.createElement('textarea'), { value: t });
    document.body.append(a); a.select(); document.execCommand('copy'); a.remove();
  }
}

// ---------- voice ----------
const canListen = (tauri && isAndroid) || 'webkitSpeechRecognition' in window;
/** Listens for one sentence. `part` gets the words so far. */
async function listenOnce(part) {
  if (tauri && isAndroid) {
    const ch = new tauri.core.Channel(); ch.onmessage = m => part(m.text);
    return (await native('listen', { onPart: ch, language: S.state.settings.lang === 'hinglish' ? 'hi-IN' : '' }))?.text || '';
  }
  return new Promise((ok, no) => {
    const r = new webkitSpeechRecognition(); let t = '';
    r.interimResults = true; r.onresult = e => { t = [...e.results].map(x => x[0].transcript).join(''); part(t); };
    r.onerror = () => no('I didn’t catch that. Please try again.'); r.onend = () => ok(t); r.start(); window.__rec = r;
  });
}
const stopListening = () => { if (tauri && isAndroid) native('listen_stop')?.catch?.(() => {}); else window.__rec?.stop(); };
/** Reads text aloud and resolves when it is finished. */
async function sayAloud(text, style) {
  const plan = await call('voice_plan', { text });
  if (plan.own) return ownVoice(plan.lines, style);
  const words = await call('aloud', { text });
  if (!words) return;
  if (tauri && isAndroid) return native('say', { text: words, style: style || 'normal' });
  if (!('speechSynthesis' in window)) return;
  return new Promise(ok => { const u = new SpeechSynthesisUtterance(words); u.onend = u.onerror = ok; speechSynthesis.cancel(); speechSynthesis.speak(u); });
}
/** Wren's own voice: while one line plays, the next is being made. */
let speaking = null;
async function ownVoice(lines, style) {
  const me = speaking = {};
  const make = l => l && speaking === me ? call('voice_line', { ...l, style }) : Promise.resolve(null);
  let next = make(lines[0]);
  for (let k = 0; k < lines.length; k++) {
    const wav = await next;
    if (!wav || speaking !== me) break;
    next = make(lines[k + 1]); next.catch(() => {});
    const url = URL.createObjectURL(new Blob([Uint8Array.from(atob(wav), c => c.charCodeAt(0))], { type: 'audio/wav' }));
    await new Promise(ok => { const a = me.audio = new Audio(url); me.end = ok; a.onended = a.onerror = ok; a.play().catch(ok); });
    URL.revokeObjectURL(url);
  }
  if (speaking === me) speaking = null;
}
const hush = () => { if (speaking) { const s = speaking; speaking = null; s.audio?.pause(); s.end?.(); call('hush').catch(() => {}); } if (tauri && isAndroid) native('hush')?.catch?.(() => {}); else window.speechSynthesis?.cancel(); };
/** The text in a photo, read on the phone. */
async function readPhoto(data) {
  if (tauri && isAndroid) return (await native('read_photo', { data }))?.text || '';
  return '';
}
