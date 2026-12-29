'use strict';
const P = { gauge: '<path d="M4.500 17a8.500 8.500 0 1 1 15 0M12 14l3.500-4.500"/><circle cx="12" cy="14" r="1.200"/>', ghost: '<path d="M5 11a7 7 0 0 1 14 0v7a1.780 1.780 0 0 1-3.100 1.400 1.650 1.650 0 0 0-2.600 0 1.650 1.650 0 0 1-2.600 0 1.650 1.650 0 0 0-2.600 0A1.780 1.780 0 0 1 5 18zM10 10h.01M14 10h.01M10 14a3.500 3.500 0 0 0 4 0"/>', pin: '<path d="m15 4.500-4 4L7 10l-1.500 1.500 7 7L14 17l1.500-4 4-4M9 15l-4.500 4.500M14.500 4 20 9.500"/>', mic: '<rect x="9" y="4" width="6" height="10" rx="3"/><path d="M6 11.500a6 6 0 0 0 12 0M12 17.500V21"/>', cam: '<path d="M4 9a2 2 0 0 1 2-2h2l1.500-2.500h5L16 7h2a2 2 0 0 1 2 2v8a2 2 0 0 1-2 2H6a2 2 0 0 1-2-2z"/><circle cx="12" cy="12.800" r="3.300"/>', film: '<rect x="4" y="5" width="16" height="14" rx="3"/><path d="m10.500 9.500 4 2.500-4 2.500z" fill="currentColor"/>', note: '<path d="M6 4h12v11l-5 5H6zM18 15h-5v5M9 9h6M9 12.500h4"/>', quiz: '<circle cx="12" cy="12" r="8"/><path d="M9.800 9.800a2.300 2.300 0 1 1 3.300 2.100c-.8.400-1.100.900-1.100 1.700M12 16.200v.1"/>', deck: '<rect x="4" y="5" width="16" height="11" rx="2"/><path d="M12 16v4M8.500 20h7M8 9h8M8 12h5"/>', spk: '<path d="M5 10v4h3l4 3.500v-11L8 10zM15.500 9.500a3.500 3.500 0 0 1 0 5M18 7a7 7 0 0 1 0 10"/>', menu: '<path d="M4 8h16M4 16h11"/>', pen: '<path d="M12 5H7a3 3 0 0 0-3 3v9a3 3 0 0 0 3 3h9a3 3 0 0 0 3-3v-5"/><path d="m10 14 .6-3L18 3.700a1.700 1.700 0 0 1 2.400 2.400L13 13.400z"/>', plus: '<path d="M12 5v14M5 12h14"/>', book: '<path d="M12 7c-2-1.600-4.500-2-8-2v13c3.500 0 6 .4 8 2 2-1.600 4.500-2 8-2V5c-3.500 0-6 .4-8 2zM12 7v13"/>', img: '<rect x="4" y="4" width="16" height="16" rx="4"/><circle cx="9" cy="9.500" r="1.400"/><path d="m5 17 4.500-4 3 2.500L16 12l4 4"/>', up: '<path d="M12 19V5M6 11l6-6 6 6"/>', stop: '<rect x="7.500" y="7.500" width="9" height="9" rx="2" fill="currentColor"/>', save: '<path d="M12 4v11M7.500 11l4.500 4.500 4.500-4.500M5 20h14"/>', redo: '<path d="M19 12a7 7 0 1 1-2.200-5.100L19 9M19 4v5h-5"/>', copy: '<rect x="9" y="9" width="11" height="11" rx="3"/><path d="M15 6V6a2 2 0 0 0-2-2H6a2 2 0 0 0-2 2v7a2 2 0 0 0 2 2"/>', share: '<path d="M12 15V4M8 8l4-4 4 4M6 12v6a2 2 0 0 0 2 2h8a2 2 0 0 0 2-2v-6"/>', find: '<circle cx="11" cy="11" r="6.500"/><path d="m16 16 4 4"/>', back: '<path d="m14.500 5-7 7 7 7"/>', chip: '<rect x="6" y="6" width="12" height="12" rx="3"/><path d="M10 3v3M14 3v3M10 18v3M14 18v3M3 10h3M3 14h3M18 10h3M18 14h3"/>', cog: '<path d="M4 8h9M17 8h3M4 16h3M11 16h9"/><circle cx="15" cy="8" r="2"/><circle cx="9" cy="16" r="2"/>', x: '<path d="m6 6 12 12M18 6 6 18"/>', file: '<path d="M13 4H8a2 2 0 0 0-2 2v12a2 2 0 0 0 2 2h8a2 2 0 0 0 2-2V9zM13 4v5h5"/>', bin: '<path d="M5 7h14M10 7V5h4v2M7 7l1 12h8l1-12"/>', down: '<path d="m7 10 5 5 5-5"/>', check: '<path d="m5 12.500 4.500 4.500L19 7.500"/>' };
const i = n => `<svg class="i" viewBox="0 0 24 24" aria-hidden="true">${P[n]}</svg>`;
const wren = c => `<svg class="${c}" viewBox="0 0 48 48" fill="currentColor" aria-hidden="true"><path d="M4 20.500 11.500 17C13.500 12.200 18 10 22.500 11.500 27 13 29.500 17.500 33.500 18.500L41 5.500c.8-1.300 2.700-.7 2.600.8C43 16 41.500 34 25.500 35.500 16 36.300 10.500 30 11 22z"/><circle cx="17.200" cy="18" r="1.700" fill="var(--bg)"/><path d="M22 35v7M28 34v8" stroke="currentColor" stroke-width="2.400" stroke-linecap="round"/></svg>`;
const $ = (s, r = document) => r.querySelector(s);
const ib = (icon, label, act, extra = '') => `<button class="ib" aria-label="${label}" data-act="${act}" ${extra}>${i(icon)}</button>`;
const gb = (n, d = 1) => n < 5e8 ? Math.round(n / 1e6) + '\u00a0MB' : (n / 1e9).toFixed(d).replace(/^0\.0$/, '0.1') + '\u00a0GB';

const S = { state: null, chat: null, title: '', msgs: [], live: {}, docs: [], photo: null, talk: false, busy: false, busyId: null, drafts: {}, q: '', films: new Set() };
let view = { name: 'chat' };

// ---------- moving around (the phone's back button walks the same path) ----------
function go(v, replace) {
  history[replace ? 'replaceState' : 'pushState'](v, '');
  show(v);
}
window.addEventListener('popstate', e => {
  if ($('dialog')) { closeSheet(); history.pushState(view, ''); return; } // Back closes a sheet first
  if ($('.shell.full')) { filmFull($('.shell.full'), false); history.pushState(view, ''); return; } // and a full-screen video
  show(e.state || { name: 'chat' });
});
function show(v) {
  settle();
  const same = view.name === v.name && view.chat === v.chat;
  view = v;
  document.body.classList.toggle('drawer-open', !!v.drawer);
  if (v.name === 'chat') {
    if (v.chat !== S.chat || !$('.comp')) openChat(v.chat ?? null);
    else if (!same) drawChat();
  } else SCREENS[v.name]?.(v);
  drawDrawer(!!v.drawer);
  adStrip();
}
const back = () => history.back();

// ---------- chat ----------
async function openChat(id) {
  keepDraft(); noCard();
  if (S.tempChat != null && id !== S.tempChat) leaveTemp();
  if (id != null) S.temp = id === S.tempChat && S.tempChat != null;
  S.chat = id; S.msgs = []; S.title = '';
  if (id != null) {
    try {
      const c = await call('chat', { id });
      if (S.chat !== id) return;
      S.msgs = c.messages; S.title = c.title; S.pinned = c.pinned; adStrip();
    } catch { S.chat = null; go({ name: 'chat' }, true); return; }
  }
  if (view.name === 'chat') drawChat();
}
/** A temporary chat is erased as soon as the person leaves it. */
function leaveTemp() {
  if (S.busy && S.msgs.some(m => m.id === S.busyId)) call('stop').catch(() => {});
  S.drafts[S.tempChat] = ''; S.tempChat = null; S.temp = false;
  call('end_temp').catch(() => {});
}
function keepDraft() { const t = $('#text'); if (t) S.drafts[S.chat ?? 'new'] = t.value; }

const askHint = () => ({ hinglish: 'Kuch bhi poochho' })[S.state.settings.lang] || 'Ask anything';
const greeting = () => {
  const lang = S.state.settings.lang;
  if (lang === 'hinglish') return 'Namaste! Aaj kya seekhna hai?';
  const h = new Date().getHours();
  return h < 5 ? 'Up late? I’m here.' : `What’s on your mind this ${h < 12 ? 'morning' : h < 18 ? 'afternoon' : 'evening'}?`;
};
const upgraded = () => S.state.unlocked, draws = () => S.state.models.image.some(m => m.installed);

// ---------- the first time ----------
function drawWelcome() {
  $('#app').innerHTML = `<div class="app welcome"><main>${wren('mark')}<h1>Welcome to Wren</h1><p class="lead">Your Hinglish tutor for maths, science and every school subject.</p>
    <div class="seg lang" role="radiogroup" aria-label="Language">${langButtons()}</div>
    <ul><li>${i('check')}<span><b>Your chats stay on this phone</b><small>No account needed.</small></span></li><li>${i('book')}<span><b>Wren can make mistakes</b><small>Its answers and voice are AI. Check what matters.</small></span></li><li>${i('img')}<span><b>Free, with ads by Google</b><small>Suitable for children, and not based on you.</small></span></li></ul></main>
    <footer><p>By continuing you agree to the <button class="link" data-act="go" data-to="terms">Terms of use</button> and <button class="link" data-act="go" data-to="privacy">Privacy policy</button>. If you are under 18, please read them with a parent or guardian.</p><button class="btn wide" data-act="agree">Agree and continue</button></footer></div>`;
}
const TERMS = '2026-12-28'; // change it when the terms change, and everyone is asked again
/** Google's ads start only after the terms are accepted. */
const startAds = () => { native('ads_start')?.then(r => { S.adChoices = !!r?.choices; if (view.name === 'settings') drawSettings(); }).catch(() => {}); };
const agreed = () => S.state.settings.terms === TERMS;
/** Offers the chat model over the blurred chat. It can be closed: sums, lessons and videos work without it. */
function popBody() {
  const m = S.state.models.basic, t = m.transfer, on = downloading(t), pct = t?.total ? Math.min(100, Math.floor(t.done / t.total * 100)) : 0;
  const size = gb(m.size);
  let b;
  if (on) b = `<div class="vrow"><b class="pct">${pct}%</b><small>${t.total ? `${gb(t.done)} of ${gb(t.total)}` : 'Starting…'}</small></div><div class="prog" role="progressbar" aria-label="Starter download" aria-valuenow="${pct}"><i style="width:${pct}%"></i></div><button class="btn quiet wide" data-act="pause" data-id="starter">Pause</button>`;
  else if (t?.state === 'paused') b = `<small>Paused at ${pct}%</small><button class="btn wide" data-act="get" data-id="starter">Continue</button>`;
  else if (t?.state === 'error') b = `<small class="bad">${esc(t.error)}</small><button class="btn wide" data-act="get" data-id="starter">Try again</button>`;
  else b = `<button class="btn wide" data-act="get" data-id="starter">Download · ${size}</button>`;
  return `<button class="ib popx" aria-label="Close" data-act="close">${i('x')}</button>${wren('mark')}<h2>Download Starter</h2><p>Chat and Wren’s voice, in one download. After that it works without internet.</p>${b}<small class="popnote">You can close this. Maths, lessons and quizzes already work, and the download is always in Models.</small>`;
}
function chatPop() {
  if (S.state.unlocked || S.state.models.starter.installed || view.name !== 'chat' || $('dialog')) return;
  sheet(popBody()).classList.add('pop');
}
function popMoved() {
  const d = $('dialog.pop'); if (!d) return;
  if (S.state.models.basic.installed) { closeSheet(); return toast('Wren is ready. Ask anything!'); }
  const t = S.state.models.basic.transfer, pct = $('.pct', d);
  if (!pct || t?.state !== 'get' || !t.total) { d.innerHTML = popBody(); return; }
  const p = Math.min(100, Math.floor(t.done / t.total * 100));
  pct.textContent = p + '%'; $('.vrow small', d).textContent = `${gb(t.done)} of ${gb(t.total)}`; $('.prog i', d).style.width = p + '%';
}
// Quick chat (Starter) or Smart chat (Advanced). Nothing is shown until both are here.
const chatModels = () => { const m = S.state.models; return [{ ...m.starter, name: 'Quick chat', about: 'Small and fast' }, { ...m.advanced, name: 'Smart chat', about: 'Better, and a little slower' }].filter(x => x?.installed); };
const switcher = () => { const l = chatModels(); return l.length < 2 ? '' : `<button class="mswitch" data-act="models" aria-haspopup="menu">${esc((l.find(x => x.id === S.state.models.talking) || l[0]).name)}${i('down')}</button>`; };

function drawChat() {
  if (!agreed()) return drawWelcome();
  const title = S.temp ? `<h1 class="temp">${i('ghost')}Temporary chat</h1>` : S.chat == null ? `<h1 class="two">${switcher()}</h1>` : `<h1 class="two"><button class="title" data-act="chat-menu"><span dir="auto">${esc(S.title)}</span>${i('down')}</button>${switcher()}</h1>`;
  $('#app').innerHTML = `<div class="app"><header class="bar">${ib('menu', 'Chats', 'drawer')}${title}${S.chat == null && !S.msgs.length ? `<button class="ib ${S.temp ? 'on' : ''}" aria-label="Temporary chat" aria-pressed="${!!S.temp}" data-act="temp">${i('ghost')}</button>` : ib('pen', 'New chat', 'new')}</header>
    ${S.chat == null && !S.msgs.length && !(S.want && S.want.chat == null) ? `<main class="home">${S.temp ? `<span class="ghost">${i('ghost')}</span><h2>${S.state.settings.lang === 'english' ? 'Ask anything, privately' : 'Khulkar poochho'}</h2><p class="lead">This chat isn’t saved. It is erased when you leave it, with any videos or pictures made here. No question is a silly one: health, the body, war, anything you want to understand.</p>` : `${wren('mark')}<h2>${greeting()}</h2><div id="setup"></div>`}</main>` : `<main class="scroll" id="scroll"></main>`}
    <div class="comp"><div id="tray"></div><div class="line">${ib('plus', 'Add a photo or file', 'plus')}<textarea id="text" rows="1" dir="auto" aria-label="Message" placeholder="${askHint()}"></textarea>${canListen ? ib('mic', 'Talk', 'talk') : ''}<button class="go" data-act="send"></button></div></div>
    <p class="foot">Runs on this phone. Wren can make mistakes.</p></div>`;
  const t = $('#text');
  t.value = S.drafts[S.chat ?? 'new'] || '';
  t.addEventListener('input', grow);
  t.addEventListener('keydown', e => {
    if (e.key === 'Enter' && !e.shiftKey && !e.isComposing && matchMedia('(pointer:fine)').matches) { e.preventDefault(); send(); }
  });
  if ($('#scroll')) {
    $('#scroll').innerHTML = S.msgs.map(m => `<div class="msg" data-id="${m.id}">${message(m)}</div>`).join('');
    drawWant();
    loadPictures();
    bottom(true);
  }
  drawSetup(); drawComposer(); grow();
}
// ---------- getting Wren's voice, right in the chat ----------
// S.want = { id: which voice, kind: 'video' | 'say' | 'talk', chat, text, look, msg }
const voiceItem = id => S.state.models[id];
const downloading = t => t && ['get', 'check'].includes(t.state);
function voiceCard() {
  const w = S.want, m = voiceItem(w.id), t = m.transfer, on = downloading(t), pct = t?.total ? Math.min(100, Math.floor(t.done / t.total * 100)) : 0;
  const next = { video: 'Your video starts by itself when it’s done.', say: 'I’ll read it to you when it’s done.', talk: 'Then you can talk to me.' }[w.kind];
  let body;
  if (m.installed) body = `<small class="done">${i('check')}Voice ready</small><button class="btn wide" data-act="vgo">${{ video: 'Make my video', say: 'Read it aloud', talk: 'Start talking' }[w.kind]}</button>`;
  else if (on) body = `<div class="vrow"><b class="pct" aria-live="off">${t.state === 'check' ? 'Checking…' : pct + '%'}</b><small>${t.total ? `${gb(t.done)} of ${gb(t.total)}` : 'Starting…'}</small></div><div class="prog" role="progressbar" aria-label="Voice download" aria-valuenow="${pct}"><i style="width:${pct}%"></i></div><small class="next">${next}</small>${t.state === 'check' ? '' : '<button class="btn quiet wide" data-act="pause" data-id="' + w.id + '">Pause</button>'}`;
  else if (t?.state === 'paused') body = `<small>Paused at ${pct}%</small><button class="btn wide" data-act="get" data-id="${w.id}">Continue</button>`;
  else if (t?.state === 'error') body = `<small class="bad">${esc(t.error)}</small><button class="btn wide" data-act="get" data-id="${w.id}">Try again</button>`;
  else body = `<small>One download. After that it works without internet.</small><button class="btn wide" data-act="get" data-id="${w.id}">Download voice · ${gb(m.size)}</button>`;
  return `<div class="card up getvoice"><b class="uptitle">Get Wren’s voice</b>${body}${m.installed ? '' : '<button class="link mid" data-act="vphone">Use my phone’s voice for now</button>'}</div>`;
}
function wantVoice(w) {
  S.want = { chat: S.chat, ...w }; S.talk = false;
  if (view.name === 'chat') { if (!$('#scroll')) drawChat(); else drawWant(); bottom(true); }
}
function dropWant() { S.want = null; $('#want')?.remove(); if (view.name === 'chat' && S.chat == null && !S.msgs.length) drawChat(); }
function drawWant() {
  const box = $('#scroll'), w = S.want; let el = $('#want');
  if (!w || !box || w.chat !== S.chat) { el?.remove(); return; }
  if (!el) { el = document.createElement('div'); el.id = 'want'; el.className = 'msg'; box.append(el); }
  el.innerHTML = `${w.kind === 'video' ? `<div class="me"><div dir="auto" class="said">${esc(w.text)}</div></div>` : ''}<div class="ai">${voiceCard()}</div>`;
}
/** The download moved. Only the numbers change while it runs, so taps on the buttons still land. */
function voiceMoved() {
  const w = S.want, el = $('#want'); if (!w) return;
  const m = voiceItem(w.id), t = m.transfer;
  if (m.installed && view.name === 'chat' && S.chat === w.chat && !S.busy && w.kind !== 'talk') return runWant();
  const pct = el && $('.pct', el);
  if (!pct || t?.state !== 'get' || !t.total) return drawWant();
  const p = Math.min(100, Math.floor(t.done / t.total * 100));
  pct.textContent = p + '%'; $('.vrow small', el).textContent = `${gb(t.done)} of ${gb(t.total)}`;
  $('.prog', el).setAttribute('aria-valuenow', p); $('.prog i', el).style.width = p + '%';
}
/** Does what the person asked for before the voice was here. */
function runWant(phone) {
  const w = S.want; if (!w) return;
  if (S.busy) return toast('Wren is still working on something.');
  if (phone) S.phoneVoice = true;
  if (w.kind === 'video') { S.want = null; $('#want')?.remove(); const t = $('#text'), keep = t.value; t.value = w.text; return send(w.look, phone).then(() => { if (keep && $('#text')) { $('#text').value = keep; grow(); } }); }
  dropWant();
  if (w.kind === 'talk') { S.talk = true; return talk(); }
  const m = S.msgs.find(m => m.id === w.msg); if (m) readOut(m);
}

function grow() {
  const t = $('#text'); if (!t) return;
  t.style.height = 'auto'; t.style.height = Math.min(t.scrollHeight, innerHeight * .32) + 'px';
  drawGo();
}
function drawGo() {
  const b = $('.go'); if (!b) return;
  const off = !S.busy && !$('#text').value.trim() && !S.photo?.file;
  b.className = 'go' + (off ? ' off' : '');
  b.setAttribute('aria-label', S.busy ? 'Stop' : 'Send');
  b.innerHTML = i(S.busy ? 'stop' : 'up');
}
function drawComposer() {
  if (!$('.comp')) return;
  $('#tray').innerHTML = (S.photo ? `<span class="doc snap"><img src="${S.photo.url}" alt=""><span>${S.photo.note}</span><button aria-label="Remove photo" data-act="unphoto">${i('x')}</button></span>` : '') + S.docs.map(d => `<span class="doc">${i('file')}<span>${esc(d.name)}</span>${d.id ? `<button aria-label="Remove ${esc(d.name)}" data-act="undoc" data-id="${d.id}">${i('x')}</button>` : '<i class="spin"></i>'}</span>`).join('');
  drawGo();
}
const LANGS = [['hinglish', 'Hinglish'], ['english', 'English']];
const langButtons = () => LANGS.map(l => `<button role="radio" aria-checked="${S.state.settings.lang === l[0]}" data-act="lang" data-v="${l[0]}">${l[1]}</button>`).join('');
function drawSetup() {
  const el = $('#setup'); if (!el) return;
  const busy = downloading(S.state.models.advanced.transfer);
  const lang = S.state.settings.lang;
  const TRY = lang === 'hinglish' ? ['Photosynthesis par video banao', 'Gravity caveman ki tarah samjhao', 'x² − 5x + 6 = 0 solve karo', draws() ? 'Jungle mein sher ki photo banao' : 'Solar system par quiz lo'] : ['Make a video about photosynthesis', 'Explain gravity like I’m a caveman', 'Solve x² − 5x + 6 = 0', ...(draws() ? ['Draw a lighthouse at sunset'] : ['Quiz me on the solar system'])];
  el.innerHTML = `${S.state.settings.lang_chosen ? '' : `<div class="seg lang" role="radiogroup" aria-label="Language">${langButtons()}</div>`}<div class="try">${TRY.map(t => `<button data-act="try" data-t="${t}">${t}</button>`).join('')}</div>${upgraded() ? '' : busy ? bundle('advanced') : `<button class="offer" data-act="go" data-to="models"><b>Get Advanced</b><span>Harder questions, in Hinglish and English</span>${i('up')}</button>`}`;
}

function message(m) {
  if (m.role === 'user') {
    const d = m.meta.docs?.map(d => `<span class="doc">${i('file')}<span>${esc(d.name)}</span></span>`).join('') || '';
    return `<div class="me">${m.meta.photo ? `<img class="shot" data-file="${esc(m.meta.photo)}" alt="Your photo">` : ''}${d ? `<div class="docs">${d}</div>` : ''}<div dir="auto" class="said">${esc(m.text)}</div></div>`;
  }
  if (S.films.has(m.id)) S.live[m.id] ??= { text: '', step: 'Waiting its turn…', meta: {} }; // the page restarted while this video waits
  const live = S.live[m.id], meta = live?.meta || m.meta, text = live ? live.text : m.text;
  if (live) return `<div class="ai"><div class="livebody">${liveBody(m, live)}</div><div class="wait"><span class="state">${esc(stateText(m, live))}</span>${adLine()}</div></div>`;
  const ad = S.adFor === m.id ? adCard() : adSpace(m.id);
  if (m.kind === 'image' && meta.file) {
    const f = `data-file="${esc(meta.file)}" data-kind="image"`;
    return `<div class="ai"><button class="picb ${esc(meta.shape || '')}" data-act="view" data-file="${esc(meta.file)}" data-alt="${esc(meta.idea || meta.prompt)}"><img class="pic" data-file="${esc(meta.file)}" alt="${esc(meta.idea || meta.prompt)}"></button><div class="acts">${ib('save', 'Save picture', 'save', f)}${ib('share', 'Share picture', 'share', f)}${ib('redo', 'Make another version', 'redo', `data-id="${m.id}"`)}</div>${ad}</div>`;
  }
  if (m.kind === 'pdf' && meta.file) {
    const f = `data-file="${esc(meta.file)}" data-kind="pdf"`;
    return `<div class="ai">${meta.note ? `<p class="note">${esc(meta.note)}</p>` : ''}<div class="pdf"><button class="pdftop" data-act="openpdf" ${f}><span class="pdfico">PDF</span><span class="pdfname"><b dir="auto">${esc(meta.name)}</b><small>${meta.pages} ${meta.pages === 1 ? 'page' : 'pages'} · tap to open</small></span></button><div class="md peek">${markdown(text)}</div><button class="link more" data-act="more">Show all</button></div><div class="acts">${ib('save', 'Save PDF', 'save', f)}${ib('share', 'Share PDF', 'share', f)}${S.msgs[S.msgs.length - 1]?.id === m.id ? ib('redo', 'Try again', 'redo', `data-id="${m.id}"`) : ''}</div>${ad}</div>`;
  }
  if (meta.quiz) return `<div class="ai">${quizCard(m)}${ad}</div>`;
  if (['video', 'notes', 'slides'].includes(m.kind) && meta.file) return `<div class="ai">${lessonCard(m, meta, text)}${ad}</div>`;
  const src = meta.sources || [];
  let h = '<div class="ai">';
  if (src.length) h += `<div class="step">${i('book')}Read ${src.length} ${src.length === 1 ? 'source' : 'sources'}${src.every(s => s.article) ? ' in your offline library' : ''}</div>`;
  const note = { empty: 'Your offline library is empty, so this comes from the model’s own memory. <button class="link" data-act="go" data-to="models">Add Wikipedia</button>', offline: 'No connection, so only your offline library was searched.', nothing: 'Nothing in your library matched, so this comes from the model’s own memory.' }[meta.note];
  if (note) h += `<p class="note">${note}</p>`;
  if (meta.read) h += `<details class="readit"><summary>${S.state.settings.lang === 'english' ? 'Question I read' : 'Maine yeh sawaal padha'}</summary><p dir="auto">${esc(meta.read)}</p></details>`;
  if (text) h += `<div class="md">${markdown(text, src)}</div>`;
  if (meta.need) { const m = meta.need === 'starter' ? S.state.models.basic : S.state.models.advanced; h += (meta.need === 'starter' ? S.state.models.starter.installed : m.installed) ? `<div class="fact">${i('check')}${S.state.settings.lang === 'english' ? 'Ready now. Ask me again.' : 'Ab ready hai. Phir se poochho.'}</div>` : `<div class="plaincard">${card(m)}</div>`; }
  if (meta.open) h += `<button class="btn" data-act="openvid" data-url="${esc(meta.open)}">Open the video</button>`;
  if (meta.tube) h += `<div class="fact">${i('check')}From the video${meta.at ? ` at ${esc(meta.at)}` : ''}: ${esc(meta.tube)}</div>`;
  if (meta.solved) h += `<div class="fact">${i('check')}Worked out exactly, not guessed</div>`;
  if (meta.fact) h += `<button class="fact" data-act="fact" data-id="${meta.fact.article}">${i('book')}Checked: ${esc(meta.fact.title)}</button>`;
  if (meta.deep) h += `<div class="fact">${i('check')}Answered with Deep thinking</div>`;
  if (meta.unsure) h += '<p class="note">I couldn’t check this one with the exact solver, so please double-check the numbers.</p>';
  if (meta.error) h += `<p class="note bad">${esc(meta.error)}</p>`;
  if (meta.stopped && !text) h += '<p class="note">Stopped.</p>';
  if (meta.cut) h += '<p class="note">This answer reached the length limit. Say “continue” for more.</p>';
  if (src.length) {
    const used = src.filter(s => new RegExp(`\\[[\\d, ]*\\b${s.n}\\b[\\d, ]*\\]`).test(text));
    h += `<div class="src">${(used.length ? used : src).map(s => `<button data-act="source" data-n="${s.n}" data-id="${m.id}"><b>${s.n}</b><span>${esc(s.title)}</span><em>${esc(s.from)}</em></button>`).join('')}</div>`;
  }
  const last = S.msgs[S.msgs.length - 1]?.id === m.id;
  h += `<div class="acts">${text ? ib('copy', 'Copy', 'copy', `data-id="${m.id}"`) : ''}${text ? ib('spk', 'Read aloud', 'say', `data-id="${m.id}"`) : ''}${last ? ib('redo', 'Try again', 'redo', `data-id="${m.id}"`) : ''}</div>`;
  if (last && meta.more) h += moreChips();
  return h + ad + '</div>';
}
const stateText = (m, l) => l.text ? (m.kind === 'pdf' ? 'Writing your PDF…' : 'Generating…') : l.step || 'Thinking…';
function liveBody(m, l) {
  if (S.films.has(m.id)) return movie(m.id, l);
  if (['video', 'notes', 'slides', 'quiz'].includes(m.kind)) return `<div class="pic making ${m.kind === 'video' ? 'filming' : 'short'}" role="img" aria-label="Making it">${wren('mark')}${l.pct ? `<div class="prog"><i style="width:${l.pct}%"></i></div>` : ''}</div>`;
  if (m.kind === 'image') return `<div class="pic making" role="img" aria-label="Making your picture">${wren('mark')}${l.pct ? `<div class="prog"><i style="width:${l.pct}%"></i></div>` : ''}</div>`;
  const src = l.meta.sources || [];
  return (src.length ? `<div class="step">${i('book')}Read ${src.length} ${src.length === 1 ? 'source' : 'sources'}</div>` : '') + (l.text ? `<div class="md">${markdown(l.text, src)}</div>` : '');
}

// ---------- ads ----------
// Google's banner is a native strip above the page (see Ads.kt). It shows in a chat once there is a
// message, so from the moment Wren starts thinking, and hides on every other screen.
let stripOn = null;
function adStrip() {
  const on = view.name === 'chat' && S.msgs.length > 0 && navigator.onLine;
  if (on === stripOn) return;
  stripOn = on;
  native('ads_show', { on })?.catch?.(() => {});
}
// If Google had no ad to give, ask again a minute later. This does nothing while one is showing.
setInterval(() => { if (stripOn && navigator.onLine && !document.hidden && !$('.shell.full')) native('ads_show', { on: true })?.catch?.(() => {}); }, 60000);
// A small Google picture ad after one finished reply in four. The page keeps a labelled space for it, and the
// native ad is shown there only while nothing moves (see Ads.kt).
const EVERY = 4;
let picAd = null, picTimer;
async function pictureAd(id) {
  if (!isAndroid || !tauri || !navigator.onLine) return;
  const n = (+localStorage.replies || 0) + 1; localStorage.replies = n;
  if (n % EVERY) return;
  const w = Math.min(($('#scroll')?.clientWidth || 340) - 40, 600);
  const r = await native('ads_card', { width: Math.round(w) }).catch(() => null);
  if (!r?.height || S.busy || S.msgs[S.msgs.length - 1]?.id !== id) return;
  picAd = { id, height: r.height }; redraw(id); settle();
}
const adSpace = id => picAd?.id === id ? `<div class="adspace" style="height:${picAd.height}px" aria-label="Advertisement"></div>` : '';
/** Hides the ad at once when anything moves, and puts it back when the page has been still for a moment. */
function settle() {
  if (!picAd) return;
  native('ads_place', { on: false })?.catch?.(() => {});
  clearTimeout(picTimer);
  picTimer = setTimeout(() => {
    const el = $('.adspace'), s = $('#scroll');
    if (!el || !s || view.name !== 'chat' || view.drawer || $('dialog')) return;
    const a = el.getBoundingClientRect(), b = s.getBoundingClientRect();
    if (a.top >= b.top && a.bottom <= b.bottom - 16) native('ads_place', { on: true, x: a.left, y: a.top })?.catch?.(() => {});
  }, 260);
}
function noCard() { if (!picAd) return; picAd = null; native('ads_place', { on: false })?.catch?.(() => {}); }
document.addEventListener('scroll', settle, true);
window.addEventListener('resize', settle);
document.addEventListener('click', () => picAd && settle(), true);
document.addEventListener('focusin', () => picAd && settle());
// The inline ads below are your own, from ads/ads.json. The list is empty while Google's are in use.
// A line beside the status while Wren works, then a small card under the newest answer.
let ads = [], adAt = Math.floor(Math.random() * 100);
const theAd = () => ads[adAt % ads.length];
const adText = a => `<i>Ad</i><span>${esc(a.line)}</span>`;
const adLine = () => ads.length ? `<button class="adline" data-act="ad" data-n="${adAt % ads.length}">${adText(theAd())}</button>` : '';
function adCard() {
  if (!ads.length) return '';
  const a = ads[S.adShown % ads.length];
  let host = ''; try { host = new URL(a.url).hostname.replace(/^www\./, ''); } catch { /* shown without an address */ }
  return `<button class="adcard" data-act="ad" data-n="${S.adShown % ads.length}">${a.image ? `<img src="${esc(a.image)}" alt="">` : ''}<span><b>${esc(a.title || a.line)}</b><small>${esc(a.text || '')}</small><em><i>Ad</i>${esc(host)}</em></span></button>`;
}
setInterval(() => {
  if (!ads.length || document.hidden) return;
  const el = $('.adline'); if (!el) return;
  adAt++;
  el.dataset.n = adAt % ads.length; el.innerHTML = adText(theAd());
}, 15000);
async function loadAds() {
  const ok = l => Array.isArray(l) ? l.filter(a => a && a.line && /^https:\/\//.test(a.url)) : [];
  try { ads = ok((await call('ads'))?.ads); } catch { /* use the built-in ones */ }
  if (!ads.length) ads = ok((await (await fetch('ads/ads.json')).json()).ads);
}

const atBottom = () => { const s = $('#scroll'); return !s || s.scrollHeight - s.scrollTop - s.clientHeight < 90; };
const bottom = force => { const s = $('#scroll'); if (s && (force || S.follow)) s.scrollTop = s.scrollHeight; };
const queued = new Set();
function redraw(id) {
  if (queued.has(id)) return;
  queued.add(id);
  requestAnimationFrame(() => {
    queued.delete(id);
    const el = $(`.msg[data-id="${id}"]`), m = S.msgs.find(m => m.id === id);
    if (!el || !m) return;
    S.follow = atBottom();
    const live = S.live[id], body = $('.livebody', el);
    if (live && S.films.has(id) && $('.movie', el)) { filmMoved(el, id, live); $('.state', el).textContent = stateText(m, live); return; }
    const playing = !live && $('.movie video', el)?.closest('.shell');
    if (live && body) { body.innerHTML = liveBody(m, live); $('.state', el).textContent = stateText(m, live); } else el.innerHTML = message(m);
    const box = playing && $('.shell', el);
    if (box) { playing.dataset.file = box.dataset.file; box.replaceWith(playing); if ($('.vmenu [data-act=vsave]', playing)) filmMenu(playing); } // the video goes on where it was
    if (live?.text) (el.querySelector('.md > :last-child li:last-child') || el.querySelector('.md > :last-child'))?.insertAdjacentHTML('beforeend', '<span class="caret"></span>');
    loadPictures(el);
    bottom();
  });
}
function moreChips() {
  return `<div class="chips"><button data-act="try" data-t="Make a video of this">${i('film')}Video</button><button data-act="try" data-t="Make handwritten notes of this">${i('note')}Notes</button><button data-act="try" data-t="Quiz me on this">${i('quiz')}Quiz</button></div>`;
}
// ---------- watching a video while it is still being made ----------
const WATCH = .4; // this much has to be ready first
const canWatch = l => l.total && l.seconds / l.total >= WATCH;
const filmPct = l => Math.min(99, canWatch(l) ? Math.floor(l.seconds / l.total * 100) : Math.min(39, l.pct || 0));
const PLAY = '<span class="playb"><svg viewBox="0 0 24 24" aria-hidden="true"><path d="M8 5.500v13l11-6.500z" fill="currentColor"/></svg></span>';
const SPEEDS = [.75, 1, 1.25, 1.5, 2], speedNow = () => +localStorage.speed || 1;
/** The bar along the bottom of a video: play, time, sound, full screen and, beside it, the three dots. */
const V = { play: '<path d="M8 5v14l11-7z"/>', stop: '<path d="M7 5h3.500v14H7zM13.500 5H17v14h-3.500z"/>', loud: '<path d="M4 9.500v5h3.500L12 19V5L7.500 9.500z"/><path d="M15 8.500a5 5 0 0 1 0 7M17.500 6a8.500 8.500 0 0 1 0 12" fill="none" stroke="currentColor" stroke-width="1.800" stroke-linecap="round"/>', mute: '<path d="M4 9.500v5h3.500L12 19V5L7.500 9.500z"/><path d="m15.500 9.500 5 5m0-5-5 5" fill="none" stroke="currentColor" stroke-width="1.800" stroke-linecap="round"/>', big: '<path d="M4.500 9V4.500H9M15 4.500h4.500V9M19.500 15v4.500H15M9 19.500H4.500V15" fill="none" stroke="currentColor" stroke-width="2"/>', small: '<path d="M9 4.500V9H4.500M19.500 9H15V4.500M15 19.500V15h4.500M4.500 15H9v4.500" fill="none" stroke="currentColor" stroke-width="2"/>', dots: '<circle cx="12" cy="5.500" r="1.900"/><circle cx="12" cy="12" r="1.900"/><circle cx="12" cy="18.500" r="1.900"/>' };
const vi = n => `<svg viewBox="0 0 24 24" fill="currentColor" aria-hidden="true">${V[n]}</svg>`;
const vbar = secs => `<div class="vbar"><div class="vrowb"><button data-act="vplay" aria-label="Play">${vi('play')}</button><span class="vtime">0:00 / ${mins(secs || 0)}</span><button data-act="vmute" aria-label="Sound off">${vi('loud')}</button><button data-act="vfull" aria-label="Full screen">${vi('big')}</button><button data-act="vdots" aria-label="More options" aria-haspopup="menu">${vi('dots')}</button></div><input class="vseek" type="range" min="0" max="1000" value="0" aria-label="Position in the video"></div>`;
const shell = (id, file, secs, inner, bar = true) => `<div class="shell" data-id="${id}" data-file="${esc(file || '')}">${inner}${bar ? vbar(secs) : ''}</div>`;
/** The small menu above the three dots. */
function filmMenu(sh, speeds) {
  $('.vmenu', sh)?.remove();
  const l = S.live[sh.dataset.id], f = sh.dataset.file, m = document.createElement('div');
  m.className = 'vmenu'; m.setAttribute('role', 'menu');
  const name = x => x === 1 ? 'Normal' : x + '×';
  m.innerHTML = speeds ? `<button data-act="vdots" data-back="1">${i('back')}Playback speed</button>${SPEEDS.map(x => `<button role="menuitemradio" aria-checked="${x === speedNow()}" data-act="vspeed" data-v="${x}">${x === speedNow() ? i('check') : '<i></i>'}${name(x)}</button>`).join('')}`
    : `<button role="menuitem" data-act="vsave" ${f ? '' : 'disabled'}>${i('save')}Download${f ? '' : `<em>${l ? filmPct(l) + '%' : ''}</em>`}</button><button role="menuitem" data-act="vspeeds">${i('gauge')}Playback speed<em>${speedNow() === 1 ? '' : name(speedNow())}</em></button>`;
  sh.append(m);
}
document.addEventListener('pointerdown', e => { if (!e.target.closest('.mmenu,.mswitch')) $('.mmenu')?.remove(); });
document.addEventListener('pointerdown', e => { if (!e.target.closest('.vmenu,[data-act=vdots]')) document.querySelectorAll('.vmenu').forEach(m => m.remove()); });
/** Full screen, done by the page: Android gives apps like this one no full screen of its own. */
function filmFull(sh, on) {
  sh.classList.toggle('full', on); document.body.classList.toggle('filmfull', on);
  const b = $('[data-act=vfull]', sh); b.innerHTML = vi(on ? 'small' : 'big'); b.setAttribute('aria-label', on ? 'Leave full screen' : 'Full screen');
  native('ads_show', { on: !on && !!stripOn })?.catch?.(() => {}); settle();
}
document.addEventListener('keydown', e => { const sh = $('.shell.full'); if (e.key === 'Escape' && sh) filmFull(sh, false); });
const filmNote = l => canWatch(l) ? 'Ready to watch. The rest is made while you watch.' : 'You can ask something else or leave Wren. The video keeps going.';
const stage = (id, l) => canWatch(l) ? `<button class="film" data-act="watch" data-id="${id}" aria-label="Play the video">${l.cover ? `<img data-page="${esc(l.cover)}" alt="">` : ''}${PLAY}</button>` : `<div class="pic making filming" role="img" aria-label="Making it">${wren('mark')}<div class="prog"><i style="width:${filmPct(l)}%"></i></div></div>`;
const movie = (id, l) => `<div class="movie" data-ready="${canWatch(l) ? 1 : ''}">${shell(id, '', l.total, stage(id, l), !!canWatch(l))}<span class="made" aria-label="Video made">${filmPct(l)}%</span><p class="note"><span>${filmNote(l)}</span> <button class="link" data-act="stopfilm" data-id="${id}">Cancel</button></p></div>`;
/** Only touches what changed: the person may be watching. */
function filmMoved(el, id, l) {
  const box = $('.movie', el), ready = !!canWatch(l);
  $('.made', box).textContent = filmPct(l) + '%';
  if (ready && !box.dataset.ready) { box.dataset.ready = 1; $('.shell', box).outerHTML = shell(id, '', l.total, stage(id, l)); $('.note span', box).textContent = filmNote(l); loadPictures(box); }
  const em = $('.vmenu [data-act=vsave] em', box); if (em) em.textContent = filmPct(l) + '%';
  const bar = $('.filming .prog i', box); if (bar) bar.style.width = filmPct(l) + '%';
}
/** Plays a film from the stretches that are ready and adds the others as they come. */
function streamFilm(id) {
  const l = S.live[id], type = `video/mp4; codecs="${l.codec}"`, v = document.createElement('video');
  if (!window.MediaSource?.isTypeSupported(type)) { toast('This phone can play it as soon as it is finished.'); return null; }
  const ms = new MediaSource(), st = (S.streams ??= {})[id] = { size: l.size, done: false };
  v.src = URL.createObjectURL(ms);
  ms.addEventListener('sourceopen', async () => {
    URL.revokeObjectURL(v.src);
    let at = 0;
    try {
      const sb = ms.addSourceBuffer(type); ms.duration = l.total;
      const idle = () => sb.updating ? new Promise(ok => sb.addEventListener('updateend', ok, { once: true })) : null;
      for (;;) {
        if (at < st.size) {
          const b = Uint8Array.from(atob(await call('film_part', { id, from: at })), c => c.charCodeAt(0));
          sb.appendBuffer(b); await idle(); at += b.length;
        } else if (st.done) break;
        else { await new Promise(ok => setTimeout(ok, 120)); if (st.gone) return; }
      }
      ms.endOfStream();
    } catch { // go on with the finished file, from the same moment
      const f = st.file, t = v.currentTime; if (f && v.isConnected) { v.src = await filmUrl(f); v.currentTime = t; v.playbackRate = speedNow(); v.play().catch(() => {}); }
    }
    delete S.streams[id];
  }, { once: true });
  return v;
}
function showVideo(v, b) {
  const sh = b.closest('.shell'), at = x => $(x, sh), btn = at('[data-act=vplay]');
  v.playsInline = true; v.setAttribute('playsinline', ''); v.disablePictureInPicture = v.disableRemotePlayback = true; v.className = 'filmv';
  v.defaultPlaybackRate = speedNow();
  let hide;
  const wake = () => { sh.classList.remove('calm'); clearTimeout(hide); if (!v.paused) hide = setTimeout(() => { if (!$('.vmenu', sh)) sh.classList.add('calm'); else wake(); }, 2600); };
  const time = () => { const d = isFinite(v.duration) ? v.duration : 0; at('.vtime').textContent = `${mins(v.currentTime)} / ${mins(d)}`; const r = at('.vseek'); if (!r.dataset.drag) r.value = d ? v.currentTime / d * 1000 : 0; r.style.setProperty('--at', r.value / 10 + '%'); };
  for (const n of ['timeupdate', 'durationchange', 'seeking']) v.addEventListener(n, time);
  v.addEventListener('loadedmetadata', () => { v.playbackRate = speedNow(); });
  for (const n of ['play', 'pause', 'ended']) v.addEventListener(n, () => { btn.innerHTML = vi(v.paused ? 'play' : 'stop'); btn.setAttribute('aria-label', v.paused ? 'Play' : 'Pause'); wake(); });
  v.addEventListener('click', () => { if (sh.classList.contains('calm')) wake(); else if (!v.paused) sh.classList.add('calm'); });
  const r = at('.vseek');
  r.addEventListener('input', () => { r.dataset.drag = 1; if (isFinite(v.duration)) v.currentTime = r.value / 1000 * v.duration; wake(); });
  r.addEventListener('change', () => { delete r.dataset.drag; });
  sh.addEventListener('pointerdown', () => { if (!sh.classList.contains('calm')) wake(); });
  b.replaceWith(v); v.play().catch(() => {}); wake();
}
const mins = s => `${Math.floor(s / 60)}:${String(Math.round(s % 60)).padStart(2, '0')}`;
function lessonCard(m, meta, text) {
  const k = m.kind, f = `data-file="${esc(meta.file)}" data-kind="${k === 'notes' ? 'pdf' : k}"`;
  let top;
  if (k === 'video') top = `<div class="movie">${shell(m.id, meta.file, meta.seconds, `<button class="film" data-act="play" data-file="${esc(meta.file)}" aria-label="Play ${esc(meta.name)}"><img data-page="${esc(meta.poster)}" alt="">${PLAY}</button>`)}</div>${meta.ai_voice ? '<small class="ailabel">AI voice</small>' : ''}${meta.voiced === false ? '<p class="note">No voice was found on this phone, so this video has captions only. Install “Speech Services by Google” to add one.</p>' : ''}`;
  else if (k === 'notes') top = `<div class="strip">${meta.pages.map((p, n) => `<button data-act="page" data-page="${esc(p)}" aria-label="Page ${n + 1}"><img data-page="${esc(p)}" alt="Handwritten notes on ${esc(meta.name)}, page ${n + 1}"></button>`).join('')}</div>`;
  else top = `<div class="strip deck">${meta.slides.map(s => `<div class="sl ${s.cover ? 'cov' : ''}"><b dir="auto">${esc(s.title)}</b>${s.pic ? `<img data-page="${esc(s.pic)}" alt="">` : ''}${s.text.map(t => `<p dir="auto">${esc(t)}</p>`).join('')}</div>`).join('')}</div>`;
  const what = { video: 'video', notes: 'notes', slides: 'slides' }[k];
  const last = S.msgs[S.msgs.length - 1]?.id === m.id;
  return `<b class="lname" dir="auto">${esc(meta.name)}</b>${top}<div class="acts">${k !== 'video' ? ib('file', k === 'slides' ? 'Open the PowerPoint file' : 'Open as PDF', 'opendoc', f) : ''}${k === 'video' ? '' : ib('save', `Save ${what}`, 'save', f)}${ib('share', `Share ${what}`, 'share', f)}${ib('redo', 'Make another version', 'redo', `data-id="${m.id}"`)}</div>${text ? `<details class="txt"><summary>Read it instead</summary><div class="md">${markdown(text)}</div></details>` : ''}${last ? `<div class="chips">${k !== 'video' ? `<button data-act="try" data-t="Make a video of this">${i('film')}Video</button>` : `<button data-act="try" data-t="Make handwritten notes of this">${i('note')}Notes</button>`}<button data-act="try" data-t="Quiz me on this">${i('quiz')}Quiz</button></div>` : ''}`;
}
/** Tap an answer, see at once if it is right, and why. */
function quizCard(m) {
  const q = m.meta.quiz, st = (S.quiz ??= {})[m.id] ??= { at: 0, got: [] };
  const good = st.got.filter((g, k) => g === q[k].right).length;
  if (st.at >= q.length) return `<div class="quiz"><b class="lname">${good === q.length ? 'Perfect!' : good * 2 >= q.length ? 'Well done!' : 'Good try!'}</b><p>You got ${good} out of ${q.length}.</p><button class="btn" data-act="quizagain" data-id="${m.id}">Try again</button></div>${S.msgs[S.msgs.length - 1]?.id === m.id ? `<div class="chips"><button data-act="try" data-t="Make a video of this">${i('film')}Video</button></div>` : ''}`;
  const x = q[st.at], pick = st.got[st.at];
  return `<div class="quiz"><small>${esc(m.meta.name)} · ${st.at + 1} of ${q.length}</small><b class="lname" dir="auto">${esc(x.ask)}</b>${x.options.map((o, n) => `<button class="opt ${pick === undefined ? '' : n === x.right ? 'yes' : n === pick ? 'no' : 'dim'}" data-act="pick" data-id="${m.id}" data-n="${n}" ${pick === undefined ? '' : 'disabled'} dir="auto">${esc(o)}</button>`).join('')}${pick === undefined ? '' : `<p class="why">${S.state.settings.lang === 'hinglish' ? (pick === x.right ? 'Sahi! ' : 'Thoda sa galat. ') : pick === x.right ? 'Right! ' : 'Not quite. '}${esc(x.why)}</p><button class="btn" data-act="quiznext" data-id="${m.id}">${st.at + 1 === q.length ? 'See my score' : 'Next'}</button>`}</div>`;
}

function loadPictures(root = document) {
  root.querySelectorAll('img[data-page]:not([src])').forEach(async im => { try { im.src = await pageUrl(im.dataset.page); } catch { im.alt = 'No longer on this phone'; } });
  root.querySelectorAll('img[data-file]:not([src])').forEach(async im => {
    try { im.src = (await pictureBlob(im.dataset.file)).url; } catch { im.alt = 'This picture is no longer on this phone'; }
  });
}

// ---------- choosing a picture style ----------
const LOOKS = [['Realistic', 'realistic photo'], ['Cartoon', 'cartoon, bold outlines'], ['3D', '3d render, soft light'], ['Painting', 'oil painting'], ['Watercolour', 'watercolour painting'], ['Anime', 'anime'], ['Pencil', 'pencil drawing'], ['Pixel art', 'pixel art']];
function chooseLook() {
  sheet(`<h2>What kind of picture?</h2><div class="looks">${LOOKS.map(l => `<button data-act="look" data-look="${l[1]}">${l[0]}</button>`).join('')}</div><form id="lookf"><input id="look" class="field" maxlength="120" placeholder="Or type your own style" aria-label="Your own style"><button class="btn">Draw it</button></form>`);
  $('#lookf').onsubmit = e => { e.preventDefault(); const v = $('#look').value.trim(); if (v) { closeSheet(); send(v); } else $('#look').focus(); };
}

async function send(look, phone) {
  if (typeof look !== 'string') look = undefined;
  if (S.busy) { call('stop'); return; }
  const t = $('#text'), text = t.value.trim() || (S.photo?.file ? (S.state.settings.lang === 'english' ? 'Solve this' : 'Isko solve karo') : '');
  if (!text || S.docs.some(d => !d.id) || S.photo?.wait) return;
  hush();
  S.busy = true; drawGo();
  const from = S.chat;
  try {
    await S.starting;
    const r = await call('send', { chat: from, text, docs: S.docs.map(d => d.id), photo: S.photo?.file, look, temp: from == null && !!S.temp, voice: phone === true ? 'phone' : undefined, online: navigator.onLine });
    if (r.choose === 'voice') { S.busy = false; t.value = ''; S.drafts[from ?? 'new'] = ''; grow(); t.blur(); return wantVoice({ id: r.id, kind: 'video', text, look }); }
    if (r.choose) { S.busy = false; drawGo(); S.talk = false; return chooseLook(); }
    t.value = ''; S.drafts[from ?? 'new'] = ''; S.docs = []; S.photo = null;
    noCard(); S.want = null;
    S.busyId = r.reply.id; S.live[r.reply.id] ??= { text: '', step: '', meta: {} };
    if (S.films.has(r.reply.id)) { S.busy = false; S.busyId = null; } // the film started before this answer arrived
    if (S.adFor) { const old = S.adFor; S.adFor = null; redraw(old); }
    if (S.chat !== from) return;
    const first = from == null;
    if (first && S.temp) S.tempChat = r.chat;
    if (first) S.pinned = false;
    S.chat = r.chat; S.title = r.title; S.msgs.push(r.user, r.reply);
    t.blur();
    if (first) { history.replaceState({ name: 'chat', chat: r.chat }, ''); view = history.state; }
    drawChat();
    stripOn = null; adStrip(); // also retries when the last try found no ad
    // the answer may have finished before this reply arrived
    if (S.early?.[r.reply.id]) { finish(S.early[r.reply.id]); delete S.early[r.reply.id]; }
  } catch (e) { S.busy = false; drawGo(); problem(e); }
}
function finish(p) {
  const id = p.message.id, film = S.films.delete(id), known = film || S.busyId === id || S.adopt;
  if (!film) S.adopt = false;
  if (!known) { (S.early ??= {})[id] = p; return; }
  if (S.streams?.[id]) Object.assign(S.streams[id], { size: S.live[id]?.size || S.streams[id].size, file: p.message.meta.file, done: !!p.message.meta.file, gone: !p.message.meta.file });
  delete S.live[id];
  if (!film || S.busyId === id) { S.busy = false; S.busyId = null; }
  if (film && p.message.meta.file && (S.chat !== p.chat || view.name !== 'chat')) toastOpen(`Video ready: ${p.message.meta.name}`, p.chat);
  const k = S.msgs.findIndex(m => m.id === id);
  if (k >= 0) {
    S.msgs[k] = p.message;
    if (!p.message.meta.error && !p.message.meta.stopped) { S.adFor = ads.length ? id : null; S.adShown = ++adAt; pictureAd(id); }
    redraw(id);
    const p2 = p.message;
    if (p2.text && !p2.meta.stopped && p2.kind !== 'video' && (S.talk || S.state.settings.speak === 'on')) readOut(p2).then(() => { if (S.talk) talk(); });
    else if (S.talk) S.talk = false;
  }
  drawGo();
}
function problem(e) {
  const s = String(e?.message || e);
  const need = s.match(/^NEED:(\w+)/)?.[1];
  if (need) {
    if (need === 'image') {
      const m = S.state.models.image[0];
      if (downloading(m.transfer)) return toast('Pictures are still downloading. This will work as soon as they’re ready.');
      return sheet(`<h2>Make pictures</h2><p>Drawing needs its own download of ${gb(m.size)}. After that it works without internet.</p><div class="btns"><button class="btn quiet" data-act="close">Not now</button><button class="btn" data-act="get-stay" data-id="${m.id}">Download</button></div>`);
    }
    const u = S.state.models.advanced;
    if (downloading(u.transfer)) return toast('Advanced is still downloading. This will work as soon as it’s ready.');
    const what = { files: 'Reading your own files', pdf: 'Writing this kind of document' }[need] || 'This';
    return sheet(`<h2>Get Advanced</h2><p>${what} needs the larger model. It’s one download of ${gb(u.size)}, and after that it works without internet.</p>
      <div class="btns"><button class="btn quiet" data-act="close">Not now</button><button class="btn" data-act="get-go" data-id="${u.id}">Download</button></div>`);
  }
  toast(s);
}

listen((ev, p) => {
  if (ev === 'models') { if (S.state) { S.state.unlocked = p.unlocked; newModels(p); } return; }
  if (ev === 'done' && !p.message) { S.films.delete(p.id); delete S.live[p.id]; return; } // its chat was deleted
  if (ev === 'done') return finish(p);
  if (ev === 'film') {
    // the rest of a video is made in the background, so the message box is free again
    if (!p.on) return;
    S.films.add(p.id);
    if (S.busyId === p.id || S.adopt) { S.busy = S.adopt = false; S.busyId = null; drawGo(); }
    return redraw(p.id);
  }
  const l = S.live[p.id] ??= { text: '', step: '', meta: {} };
  if (ev === 'filmpart') { Object.assign(l, p); if (p.size && S.streams?.[p.id]) S.streams[p.id].size = p.size; }
  if (ev === 'token') l.text += p.text;
  if (ev === 'step') l.step = p.text;
  if (ev === 'sources') l.meta = p.meta;
  if (ev === 'progress') l.pct = p.total > 1 ? Math.max(4, Math.round(p.done / p.total * 100)) : 0;
  redraw(p.id);
});

// Progress arrives several times a second. Only move the bar then: redrawing the page
// would swallow a tap on Pause that lands in between.
function newModels(p) {
  const shape = m => JSON.stringify(m, (k, v) => (k === 'done' ? undefined : v));
  const same = shape(p) === shape(S.state.models);
  S.state.models = p;
  voiceMoved(); popMoved();
  if (!same) S.msgs.filter(m => m.meta?.need).forEach(m => redraw(m.id));
  if (!same) { drawSetup(); if (view.name === 'models') drawModels(); if (view.name === 'settings') drawSettings(); if (view.name === 'library') drawLibrary(); return; }
  for (const m of [p.basic, p.advanced, ...p.image, ...p.old, p.voice].filter(Boolean)) document.querySelectorAll(`.card[data-id="${m.id}"]`).forEach(el => {
    const t = document.createElement('div'); t.innerHTML = el.classList.contains('up') ? bundle(m.id === 'starter' ? 'basic' : 'advanced') : card(m);
    const bar = $('.prog i', el), next = $('.prog i', t);
    if (bar && next) { bar.style.width = next.style.width; $('small', el).textContent = $('small', t).textContent; }
  });
}

// ---------- drawer ----------
async function drawDrawer(open) {
  const L = $('#layer');
  if (!open) { if (L.firstChild) { L.classList.remove('in'); setTimeout(() => { if (!view.drawer) L.innerHTML = ''; }, 220); } return; }
  if (L.firstChild) { L.classList.add('in'); return; }
  S.q = '';
  L.innerHTML = `<div class="scrim" data-act="back"></div><nav class="drawer"><div class="brand">${wren('')}Wren</div>
    <button class="nav" data-act="new">${i('pen')}New chat</button>
    <label class="nav search">${i('find')}<input id="q" type="search" placeholder="Search chats" autocomplete="off"></label>
    <button class="nav" data-act="go" data-to="images">${i('img')}Images</button><button class="nav" data-act="go" data-to="library">${i('book')}Library</button>
    <div class="talks" id="talks"></div><button class="nav" data-act="go" data-to="models">${i('chip')}Models</button><button class="nav" data-act="go" data-to="settings">${i('cog')}Settings</button></nav>`;
  if (open !== 'peek') requestAnimationFrame(() => L.classList.add('in'));
  $('#q').addEventListener('input', e => { S.q = e.target.value; drawTalks(); });
  drawTalks();
}
async function drawTalks() {
  const q = S.q, list = await call('chats', { q });
  if (q !== S.q || !$('#talks')) return;
  const row = c => `<button class="talk ${c.id === S.chat ? 'cur' : ''}" data-act="open" data-id="${c.id}" data-pinned="${c.pinned ? 1 : ''}" data-title="${esc(c.title)}"><span dir="auto">${esc(c.title)}</span>${c.pinned ? i('pin') : c.icon ? i({ image: 'img', pdf: 'file', video: 'film', notes: 'note', slides: 'deck', quiz: 'quiz' }[c.icon] || 'book') : ''}</button>`;
  const part = (name, l) => l.length ? `<h4>${name}</h4>${l.map(row).join('')}` : '';
  $('#talks').innerHTML = part('Pinned', list.filter(c => c.pinned)) + part('Recent', list.filter(c => !c.pinned)) || `<p class="none">${q ? 'No chats match.' : 'Your chats will appear here.'}</p>`;
}

// ---------- other screens ----------
const page = (title, body, cls = '') => { keepDraft(); $('#app').innerHTML = `<div class="app"><header class="bar">${ib('back', 'Back', 'back')}<h1>${title}</h1><span class="ib"></span></header><main class="scroll set ${cls}" id="page">${body}</main></div>`; };

function card(m) {
  const t = m.transfer, on = t && ['get', 'check', 'index'].includes(t.state);
  let btn, note = `${m.about} · ${gb(m.size)}`, bar = '';
  if (on) {
    btn = t.state === 'check' ? '' : `<button class="get q" data-act="pause" data-id="${m.id}">Pause</button>`;
    const pct = t.total ? Math.min(100, t.done / t.total * 100) : 0;
    note = t.state === 'check' ? 'Checking that it works…' : t.state === 'index' ? 'Adding articles to your library…' : t.total ? `${t.update ? 'Updating' : 'Downloading'} · ${Math.floor(pct)}% · ${gb(t.done)} of ${gb(t.total)}` : 'Starting…';
    bar = `<div class="prog" role="progressbar" aria-valuenow="${Math.round(pct)}"><i style="width:${pct}%"></i></div>`;
  } else if (t?.state === 'paused') {
    btn = `<button class="get" data-act="get" data-id="${m.id}">Continue</button>`; note = `Paused at ${t.total ? Math.floor(t.done / t.total * 100) : 0}% · ${gb(t.done)} of ${gb(t.total || m.size)}`;
  } else if (t?.state === 'error') {
    btn = `<button class="get" data-act="get" data-id="${m.id}">Try again</button>`; note = `<span class="bad">${esc(t.error)}</span>`;
  } else if (m.update) btn = `<button class="get" data-act="get" data-id="${m.id}">Update</button>`;
  else if (m.installed) btn = m.active ? `<span class="get ok">${i('check')}${[S.state.models.library.id, 'thinker', 'voice', 'desi'].includes(m.id) ? 'Ready' : 'In use'}</span>` : `<button class="get q" data-act="use" data-id="${m.id}">Use</button>`;
  else btn = `<button class="get" data-act="get" data-id="${m.id}">${m.id === 'voice' ? 'Download' : 'Get'}</button>`;
  const more = m.installed && !on ? `<button class="link rm" data-act="remove" data-id="${m.id}" data-name="${esc(m.name)}">Remove</button>` : '';
  return `<div class="card" data-id="${m.id}"><b>${esc(m.name)}</b><small>${note}</small>${btn}${bar}${more}</div>`;
}
const toggle = (key, on, title, text) => `<button class="card" role="switch" aria-checked="${on}" data-act="toggle" data-key="${key}"><b>${title}</b><small>${text}</small><span class="sw ${on ? 'on' : ''}"><i></i></span></button>`;
const autoCard = () => toggle('auto_update', S.state.settings.auto_update !== 'off', 'Update models automatically', isIOS ? 'Wren checks for updates and asks before downloading' : 'Only on Wi-Fi');

// Only two downloads: everything Wren needs, and one larger model.
const GIVES = {
  basic: ['Everything you need to start', [['pen', 'Chat', 'Ask freely in English'], ['spk', 'Wren’s voice', 'Hinglish and English, on any topic']]],
  advanced: ['One larger model', [['pen', 'Harder questions', 'In Hinglish and English'], ['film', 'Videos on any topic', 'Not only the built-in lessons'], ['cam', 'Solve from a photo', 'Books, question papers and handwriting'], ['file', 'Your files', 'Ask about PDFs and documents']]],
};
function bundle(k) {
  const u = S.state.models[k], t = u.transfer, on = downloading(t), pct = t?.total ? Math.min(100, Math.floor(t.done / t.total * 100)) : 0, [sub, list] = GIVES[k];
  let foot;
  if (on) foot = `<small>${t.state === 'check' ? 'Checking that it works…' : t.total ? `${pct}% · ${gb(t.done)} of ${gb(t.total)}` : 'Starting…'}</small><div class="prog" role="progressbar" aria-valuenow="${pct}"><i style="width:${pct}%"></i></div>${t.state === 'check' ? '' : `<button class="btn quiet wide" data-act="pause" data-id="${u.id}">Pause</button>`}`;
  else if (t?.state === 'paused') foot = `<small>Paused at ${pct}%</small><button class="btn wide" data-act="get" data-id="${u.id}">Continue</button>`;
  else if (t?.state === 'error') foot = `<small class="bad">${esc(t.error)}</small><button class="btn wide" data-act="get" data-id="${u.id}">Try again</button>`;
  else if (u.update) foot = `<button class="btn wide" data-act="get" data-id="${u.id}">Update</button>`;
  else if (u.installed) foot = `<small class="done">${i('check')}Ready. Works without internet.</small><button class="link mid" data-act="remove" data-id="${u.id}" data-name="${u.name}">Remove</button>`;
  else foot = `<button class="btn wide" data-act="get" data-id="${u.id}">Download · ${gb(u.size)}</button>`;
  return `<div class="card up" data-id="${u.id}"><b class="uptitle">${u.name}</b><small class="upsub">${sub}</small><ul>${list.map(g => `<li>${i(g[0])}<span><b>${g[1]}</b><small>${g[2]}</small></span></li>`).join('')}</ul>${foot}</div>`;
}
function drawModels() {
  const m = S.state.models, y = $('#page')?.scrollTop || 0;
  // what someone downloaded on another screen or in an earlier version, so it can be removed again
  const more = [...m.chat, ...m.image, m.thinker, m.voice, ...m.old].filter(x => x && (x.installed || x.transfer));
  const body = `<p class="lead">Maths, lessons, notes and quizzes are built in. Both downloads work without internet.</p>${bundle('basic')}${bundle('advanced')}
    ${more.length ? `<div class="sec">Also on this phone</div>${more.map(card).join('')}` : ''}
    <div class="gap"></div>${autoCard()}<button class="link mid" data-act="check">Check for updates now</button>`;
  if (view.name === 'models' && $('#page')?.dataset.p === 'models') $('#page').innerHTML = body; else { page('Models', body); $('#page').dataset.p = 'models'; }
  $('#page').scrollTop = y;
}
async function drawLibrary() {
  const docs = await call('docs');
  if (view.name !== 'library') return;
  page('Library', `<p class="lead">Research reads from here, even without internet.</p><div class="sec">Encyclopedia</div><div class="card"><b>Encyclopedia</b><small>${S.state.models.library.core || S.state.models.library.installed ? 'Simple English Wikipedia' : '10,000 short articles'}</small><span class="get ok">${i('check')}Ready</span></div>
    <div class="sec">Your files</div>${docs.map(d => `<div class="card"><b>${esc(d.name)}</b><small>${d.chars.toLocaleString()} characters</small>${ib('bin', 'Remove ' + esc(d.name), 'rmdoc', `data-id="${d.id}" data-name="${esc(d.name)}"`)}</div>`).join('') || '<p class="none">Add a PDF, Word or text file and Wren can answer questions about it.</p>'}
    <button class="btn wide" data-act="file" data-lib="1">Add a file</button>`);
}
async function drawImages() {
  const list = await call('images');
  if (view.name !== 'images') return;
  page('Images', list.length ? `<div class="grid">${list.map(p => `<button data-act="view" data-file="${esc(p.file)}" data-alt="${esc(p.prompt)}" data-chat="${p.chat}"><img data-file="${esc(p.file)}" alt="${esc(p.prompt)}"></button>`).join('')}</div>` : '<p class="none">Pictures you make will appear here. Type “draw a lighthouse at sunset” in a chat.</p>', 'pics');
  loadPictures();
}
/** Five girls live in the one voice download. */
const girls = () => `<div class="seg girls" role="radiogroup" aria-label="Which voice">${[1, 2, 3, 4, 5].map(n => `<button role="radio" aria-checked="${+S.state.settings.girl === n}" data-act="girl" data-v="${n}">${n}</button>`).join('')}</div>`;
const hello = () => S.state.settings.lang === 'english' ? 'Hello! This is my voice. What shall we learn today?' : 'Namaste! Main Wren hoon. Chalo, aaj kuch naya seekhte hain!';
const voiceNote = (id, use) => `${use === 'phone' ? '<p class="lead">The reading voice already on your phone, often Google’s. It needs no Wren download, but it’s a different voice from Wren’s.</p>' : `<p class="lead">Wren’s AI voice is made on this phone, in Hinglish and English, without internet.</p>`}${use === 'phone' ? '' : girls()}${card(voiceItem(id))}`;
function drawSettings() {
  const s = S.state.settings, y = $('#page')?.dataset.p === 'settings' ? $('#page').scrollTop : 0;
  page('Settings', `<div class="sec">Appearance</div><div class="seg" role="radiogroup" aria-label="Appearance">${['system', 'light', 'dark'].map(t => `<button role="radio" aria-checked="${s.theme === t}" data-act="theme" data-t="${t}">${t[0].toUpperCase() + t.slice(1)}</button>`).join('')}</div>
    <div class="sec">Text size</div>${sizeBar()}
    <div class="sec">Language</div><div class="seg" role="radiogroup" aria-label="Language">${langButtons()}</div><p class="lead">${{ hinglish: 'Hindi in English letters, mixed with English. You can also write in plain English.', english: 'Write in Hinglish any time and Wren answers in Hinglish.' }[s.lang]}</p>
    <div class="sec">Voice</div><div class="seg" role="radiogroup" aria-label="Voice">${[['wren', 'Wren'], ['phone', 'Phone’s own']].map(v => `<button role="radio" aria-checked="${(s.voice === 'phone' ? 'phone' : 'wren') === v[0]}" data-act="voice" data-v="${v[0]}">${v[1]}</button>`).join('')}</div>${voiceNote('voice', s.voice)}${toggle('speak', s.speak === 'on', 'Read answers aloud', 'Tap the microphone to talk to Wren.')}
    <div class="sec">Presentations</div>${toggle('photos', s.photos === 'on', 'Pictures in slides', 'Online, photos come from Wikimedia Commons and only the topic is sent. Offline, Wren makes the pictures itself if you have downloaded pictures.')}
    <div class="sec">Research</div>${toggle('web', s.web === 'on', 'Also search Wikipedia online', 'When you ask Wren to research something and you’re connected, the topic is also sent to Wikipedia. Off, your chats never leave this phone.')}
    <div class="sec">Models</div>${autoCard()}
    <div class="sec">Your data</div><div class="card"><b>Your chats stay on this phone</b><small>Chats, pictures and files are never uploaded.</small></div>${isAndroid || S.adChoices ? `<div class="card"><b>Ads by Google</b><small>Shown when you’re online. Wren is made for learners of every age, so ads are always family-friendly and not based on you. Google never gets your chats.</small></div>${S.adChoices ? '<button class="btn wide quiet" data-act="adprivacy">Ad privacy choices</button>' : ''}` : ''}<button class="btn wide quiet bad" data-act="wipe">Delete all chats and pictures</button>
    <button class="link mid" data-act="go" data-to="about">About Wren</button>`);
  $('#page').dataset.p = 'settings'; $('#page').scrollTop = y;
}
function drawAbout() {
  const m = S.state.models, all = [{ name: 'Starter', licence: m.starter.licence }, ...m.chat, ...m.image, m.library];
  page('About', `<div class="about">${wren('mark')}<h2>Wren</h2><p class="lead">Version 1.5.0</p></div><div class="sec">Models and library</div>${all.map(x => `<div class="card"><b>${esc(x.name)}</b><small>Licence: ${esc(x.licence)}</small></div>`).join('')}
    <div class="sec">Built with</div><p class="lead">llama.cpp, stable-diffusion.cpp and ggml (MIT), Real-ESRGAN (BSD 3-Clause), Google Mobile Ads SDK (Android version), Supertonic 3 (OpenRAIL-M), ONNX Runtime (MIT), OpenH264 (BSD 2-Clause), rusty_aac (Apache 2.0), tiny-skia and ttf-parser (BSD and MIT), Tabler Icons and Fluent Emoji (MIT), Patrick Hand and Kalam (SIL Open Font License), DejaVu fonts, Tauri (MIT and Apache 2.0), SQLite (public domain), Newsreader and Instrument Sans (SIL Open Font License). Encyclopedia text comes from Wikipedia contributors, CC BY-SA 4.0. Diagrams and photos in the lessons come from OpenStax textbooks (Rice University), CC BY 4.0, cropped and made smaller. Access the books for free at openstax.org.</p><p class="lead">Ideas from DeepTutor, ManimGX, i-have-adhd, LearnHarness and Frametell. See the licences for details.</p><button class="link mid" data-act="go" data-to="licences">Read the licences</button><button class="link mid" data-act="go" data-to="terms">Terms of use</button><button class="link mid" data-act="go" data-to="privacy">Privacy policy</button>`);
}
async function drawLegal(title, file) {
  page(title, '');
  const t = await (await fetch(file)).text();
  $('#page').innerHTML = `<div class="ai read legaltext"><div class="md">${markdown(t.replace(/^# .*\n/, ''))}</div></div>`;
}
async function drawLicences() {
  page('Licences', '');
  const t = await (await fetch('licences.txt')).text();
  if (view.name === 'licences') $('#page').innerHTML = `<pre class="legal">${esc(t)}</pre>`;
}
async function drawArticle(v) {
  page('', '');
  try {
    const a = await call('article', { id: v.id });
    if (view !== v) return;
    const body = a.body.split(/\s*(={2,4} [^=]+ ={2,4})\s*/).map(p => /^={2,4} /.test(p) ? `<h3>${esc(p.replace(/=/g, '').trim())}</h3>` : p.split('\n').filter(x => x.trim()).map(x => `<p dir="auto">${esc(x)}</p>`).join('')).join('');
    page('Library', `<article class="ai read"><h2 dir="auto">${esc(a.title)}</h2>${body}</article>`);
  } catch (e) { toast(e); back(); }
}
// ---------- text size ----------
// The iPhone's seven reading sizes: 14, 15, 16, 17 (normal), 19, 21 and 23. Every size in style.css is multiplied by --fs.
const SIZES = [14, 15, 16, 17, 19, 21, 23], SIZE_NAMES = ['Smallest', 'Smaller', 'Small', 'Normal', 'Large', 'Larger', 'Largest'];
const sizeNow = () => Math.min(7, Math.max(1, +S.state?.settings.size || 4));
const textSize = n => document.documentElement.style.setProperty('--fs', SIZES[n - 1] / 17);
const sizeBar = () => `<div class="tsbar"><b aria-hidden="true">A</b><div class="track">${SIZES.map((_, k) => `<i style="left:calc(14px + (100% - 28px)*${k / 6})"></i>`).join('')}<input id="ts" type="range" min="1" max="7" step="1" value="${sizeNow()}" aria-label="Text size" aria-valuetext="${SIZE_NAMES[sizeNow() - 1]}"></div><b aria-hidden="true">A</b></div>`;
document.addEventListener('input', e => {
  if (e.target.id !== 'ts') return;
  const v = +e.target.value, bar = e.target, page = $('#page'), y = bar.getBoundingClientRect().top;
  S.state.settings.size = String(v); textSize(v); bar.setAttribute('aria-valuetext', SIZE_NAMES[v - 1]);
  page.scrollTop += bar.getBoundingClientRect().top - y; // the line stays under the finger while the words around it grow
  call('set', { key: 'size', value: String(v) }).catch(() => {});
});
async function drawView(v) {
  keepDraft();
  if (v.page) {
    $('#app').innerHTML = `<div class="app viewer"><header class="bar">${ib('back', 'Back', 'back')}<h1></h1><span class="ib"></span></header><main class="zoom"><img data-page="${esc(v.page)}" alt="Handwritten notes"></main></div>`;
    return loadPictures();
  }
  $('#app').innerHTML = `<div class="app viewer"><header class="bar">${ib('back', 'Back', 'back')}<h1></h1><span class="ib"></span></header><main><img data-file="${esc(v.file)}" alt="${esc(v.alt || '')}"></main><p dir="auto">${esc(v.alt || '')}</p>
    <div class="btns">${v.chat && v.chat !== S.chat ? `<button class="btn quiet" data-act="open" data-id="${v.chat}">Open chat</button>` : ''}<button class="btn quiet" data-act="share" data-file="${esc(v.file)}">Share</button><button class="btn" data-act="save" data-file="${esc(v.file)}">Save</button></div></div>`;
  loadPictures();
}
const SCREENS = { models: drawModels, library: drawLibrary, images: drawImages, settings: drawSettings, about: drawAbout, licences: drawLicences, terms: () => drawLegal('Terms of use', 'terms.md'), privacy: () => drawLegal('Privacy policy', 'privacy.md'), article: drawArticle, view: drawView };

// ---------- sheets and messages ----------
function sheet(html) {
  closeSheet();
  const d = document.createElement('dialog');
  d.className = 'sheet'; d.innerHTML = html;
  d.addEventListener('click', e => { if (e.target === d) closeSheet(); });
  d.addEventListener('close', () => d.remove());
  document.body.append(d); d.showModal();
  return d;
}
function closeSheet() { document.querySelectorAll('dialog').forEach(d => { d.close(); d.remove(); }); }
const confirmSheet = (title, text, yes, fn) => { sheet(`<h2>${title}</h2><p>${text}</p><div class="btns"><button class="btn quiet" data-act="close">Cancel</button><button class="btn danger" id="yes">${yes}</button></div>`); $('#yes').onclick = () => { closeSheet(); fn(); }; };
let toastTimer;
function toast(t) { const el = $('#toast'); el.textContent = String(t?.message || t); el.classList.add('in'); clearTimeout(toastTimer); toastTimer = setTimeout(() => el.classList.remove('in'), 4500); }
function toastOpen(t, chat) { toast(t); $('#toast').insertAdjacentHTML('beforeend', ` <button data-act="open" data-id="${chat}">Watch</button>`); clearTimeout(toastTimer); toastTimer = setTimeout(() => $('#toast').classList.remove('in'), 9000); }
const tryIt = async f => { try { return await f(); } catch (e) { problem(e); } };

function chatMenu(id, title, pinned) {
  sheet(`<h2 dir="auto">${esc(title)}</h2><button class="nav" id="pin">${i('pin')}${pinned ? 'Unpin' : 'Pin to top'}</button><button class="nav" id="ren">${i('pen')}Rename</button><button class="nav bad" id="del">${i('bin')}Delete</button>`);
  $('#pin').onclick = () => tryIt(async () => { closeSheet(); await call('pin_chat', { id, on: !pinned }); if (S.chat === id) S.pinned = !pinned; if (view.drawer) drawTalks(); toast(pinned ? 'Unpinned.' : 'Pinned to the top.'); });
  $('#ren').onclick = () => {
    sheet(`<h2>Rename chat</h2><input id="name" class="field" maxlength="80" dir="auto" value="${esc(title)}"><div class="btns"><button class="btn quiet" data-act="close">Cancel</button><button class="btn" id="ok">Save</button></div>`);
    $('#name').select();
    $('#ok').onclick = () => tryIt(async () => { const t = $('#name').value.trim(); closeSheet(); if (!t) return; await call('rename_chat', { id, title: t }); if (S.chat === id) { S.title = t; const s = $('.title span'); if (s) s.textContent = t; } if (view.drawer) drawTalks(); });
  };
  $('#del').onclick = () => confirmSheet('Delete this chat?', 'Its messages and pictures will be gone from this phone.', 'Delete', () => tryIt(async () => { await call('delete_chat', { id }); if (view.drawer) drawTalks(); if (S.chat === id) { S.chat = null; S.msgs = []; if (view.drawer) { history.replaceState({ ...view, chat: undefined }, ''); view = history.state; drawChat(); } else go({ name: 'chat' }, true); } }));
}

// ---------- taps ----------
const ACT = {
  drawer: () => { document.activeElement?.blur(); go({ ...view, drawer: true }); },
  back,
  close: () => closeSheet(),
  agree: () => { S.state.settings.terms = TERMS; S.state.settings.lang_chosen = true; call('set', { key: 'terms', value: TERMS }); call('set', { key: 'lang', value: S.state.settings.lang }); startAds(); drawChat(); S.starting?.then(chatPop); },
  models: b => {
    if ($('.mmenu')) return $('.mmenu').remove();
    const m = document.createElement('div'); m.className = 'mmenu'; m.setAttribute('role', 'menu');
    m.innerHTML = chatModels().map(x => `<button role="menuitemradio" aria-checked="${x.id === S.state.models.talking}" data-act="talkwith" data-id="${x.id}">${x.id === S.state.models.talking ? i('check') : '<i></i>'}<span><b>${esc(x.name)}</b><small>${esc(x.about)}</small></span></button>`).join('');
    $('.bar').append(m);
  },
  talkwith: b => tryIt(async () => { $('.mmenu')?.remove(); await call('use', { id: b.dataset.id }); S.state = await call('state'); keepDraft(); drawChat(); }),
  temp: () => { S.temp = !S.temp; keepDraft(); drawChat(); },
  new: () => { S.temp = false; S.docs = []; leaveDrawer({ name: 'chat' }); setTimeout(() => $('#text')?.focus(), 60); },
  open: b => { $('#toast').classList.remove('in'); leaveDrawer({ name: 'chat', chat: +b.dataset.id }); },
  go: b => leaveDrawer({ name: b.dataset.to }),
  try: b => { $('#text').value = b.dataset.t; send(); },
  ad: b => { const a = ads[+b.dataset.n]; if (!a) return; if (!navigator.onLine) return toast('This link needs an internet connection.'); tryIt(() => openLink(a.url)); },
  adprivacy: () => tryIt(() => native('ads_privacy')),
  fact: b => go({ name: 'article', id: +b.dataset.id }),
  more: b => { const p = b.previousElementSibling; const open = p.classList.toggle('open'); b.textContent = open ? 'Show less' : 'Show all'; },
  openpdf: b => tryIt(() => openDoc(b.dataset.file, 'pdf')),
  send: () => send(),
  look: b => { closeSheet(); send(b.dataset.look); },
  plus: () => sheet(`<h2>Add</h2><button class="nav" data-act="pickphoto" data-from="camera">${i('cam')}Take a photo of a question</button><button class="nav" data-act="pickphoto" data-from="photo">${i('img')}Choose a photo</button><button class="nav" data-act="file">${i('file')}Add a PDF or document</button>`),
  pickphoto: b => { closeSheet(); $('#' + b.dataset.from).click(); },
  unphoto: () => { S.photo = null; drawComposer(); },
  talk: () => { if (S.talk) { S.talk = false; hush(); stopListening(); return; }
    const id = 'voice';
    if (S.state.settings.voice !== 'phone' && !S.phoneVoice && !voiceItem(id).installed) return wantVoice({ id, kind: 'talk' });
    S.talk = true; talk(); },
  say: b => tryIt(async () => {
    const m = S.msgs.find(m => m.id === +b.dataset.id); if (S.saying === m.id) { S.saying = null; return hush(); }
    if (!S.phoneVoice) { const { get } = await call('voice_plan', { text: m.text }); if (get) return wantVoice({ id: get, kind: 'say', msg: m.id }); }
    readOut(m);
  }),
  play: async b => {
    if (b.dataset.on) return; b.dataset.on = 1; hush();
    try { const v = document.createElement('video'); v.src = await filmUrl(b.dataset.file); showVideo(v, b); } catch (e) { delete b.dataset.on; toast(e); }
  },
  watch: b => { hush(); const v = streamFilm(+b.dataset.id); if (v) showVideo(v, b); },
  vplay: b => { const v = $('video', b.closest('.shell')); if (!v) return $('.film', b.closest('.shell')).click(); if (v.paused) { hush(); v.play().catch(() => {}); } else v.pause(); },
  vmute: b => { const v = $('video', b.closest('.shell')); if (!v) return; v.muted = !v.muted; b.innerHTML = vi(v.muted ? 'mute' : 'loud'); b.setAttribute('aria-label', v.muted ? 'Sound on' : 'Sound off'); },
  vfull: b => { const sh = b.closest('.shell'); if (!$('video', sh)) $('.film', sh).click(); filmFull(sh, !sh.classList.contains('full')); },
  vdots: b => { const sh = b.closest('.shell'); if ($('.vmenu', sh) && !b.dataset.back) $('.vmenu', sh).remove(); else filmMenu(sh); },
  vspeeds: b => filmMenu(b.closest('.shell'), true),
  vspeed: b => { localStorage.speed = b.dataset.v; document.querySelectorAll('video.filmv').forEach(v => { v.playbackRate = v.defaultPlaybackRate = speedNow(); }); b.closest('.vmenu').remove(); },
  vsave: b => { const f = b.closest('.shell').dataset.file; b.closest('.vmenu').remove(); tryIt(async () => { const m = await saveFile(f, 'video'); if (m) toast(m); }); },
  page: b => go({ name: 'view', page: b.dataset.page }),
  opendoc: b => tryIt(() => openDoc(b.dataset.file, b.dataset.kind)),
  pick: b => { const m = S.msgs.find(m => m.id === +b.dataset.id); S.quiz[m.id].got[S.quiz[m.id].at] = +b.dataset.n; redraw(m.id); },
  quiznext: b => { S.quiz[+b.dataset.id].at++; redraw(+b.dataset.id); },
  quizagain: b => { S.quiz[+b.dataset.id] = { at: 0, got: [] }; redraw(+b.dataset.id); },
  file: b => { closeSheet(); if (!S.state.unlocked) return problem('NEED:files'); $('#file').dataset.lib = b.dataset.lib || ''; $('#file').click(); },
  openvid: b => { if (!navigator.onLine) return toast('This link needs an internet connection.'); tryIt(() => openLink(b.dataset.url)); },
  undoc: b => { S.docs = S.docs.filter(d => d.id !== +b.dataset.id); drawComposer(); },
  'chat-menu': () => chatMenu(S.chat, S.title, S.pinned),
  copy: async b => { const m = S.msgs.find(m => m.id === +b.dataset.id); await copyText(m.text.replace(/\s?\[\d(?:, ?\d)*\]/g, m.meta.sources ? '' : '$&')); b.innerHTML = i('check'); setTimeout(() => { b.innerHTML = i('copy'); }, 1500); },
  redo: b => tryIt(async () => {
    if (S.busy) return toast('Wren is still working on something.');
    const id = +b.dataset.id;
    S.busy = true; S.busyId = id; S.live[id] = { text: '', step: '', meta: {} };
    try { await call('redo', { id, online: navigator.onLine }); } catch (e) { S.busy = false; S.busyId = null; delete S.live[id]; redraw(id); throw e; }
    drawGo(); redraw(id);
  }),
  save: b => tryIt(async () => { const m = await saveFile(b.dataset.file, b.dataset.kind || 'image'); if (m) toast(m); }),
  share: b => tryIt(() => shareFile(b.dataset.file, b.dataset.kind || 'image')),
  view: b => go({ name: 'view', file: b.dataset.file, alt: b.dataset.alt, chat: b.dataset.chat ? +b.dataset.chat : null }),
  source: b => { const s = S.msgs.find(m => m.id === +b.dataset.id)?.meta.sources.find(s => s.n === +b.dataset.n); if (s?.article) go({ name: 'article', id: s.article }); else if (s?.url) tryIt(() => openLink(s.url)); },
  get: b => tryIt(async () => { await call('get', { id: b.dataset.id }); awake(); }),
  'get-stay': b => { closeSheet(); ACT.get(b); toast('Pictures are downloading. I’ll tell you when they’re ready.'); },
  'get-go': b => { closeSheet(); ACT.get(b); go({ name: 'models' }); },
  stopfilm: b => { b.disabled = true; call('stop', { id: +b.dataset.id }); },
  pause: b => call('pause', { id: b.dataset.id }),
  use: b => tryIt(() => call('use', { id: b.dataset.id })),
  remove: b => confirmSheet(`Remove ${esc(b.dataset.name)}?`,  'This frees up space. You can download it again later.', 'Remove', () => tryIt(async () => { await call('remove', { id: b.dataset.id }); await starter(); })),
  rmdoc: b => confirmSheet(`Remove ${esc(b.dataset.name)}?`, 'Wren will no longer be able to read it.', 'Remove', () => tryIt(async () => { await call('remove_doc', { id: +b.dataset.id }); drawLibrary(); })),
  toggle: b => tryIt(async () => { const k = b.dataset.key, on = b.getAttribute('aria-checked') !== 'true'; await call('set', { key: k, value: on ? 'on' : 'off' }); S.state.settings[k] = on ? 'on' : 'off'; b.setAttribute('aria-checked', on); $('.sw', b).classList.toggle('on', on); }),
  lang: b => { const s = S.state.settings; s.lang = b.dataset.v; if (!agreed()) { s.lang_chosen = true; return drawWelcome(); } s.lang_chosen = true; call('set', { key: 'lang', value: s.lang }); if (view.name === 'settings') drawSettings(); else { keepDraft(); drawChat(); } },
  voice: b => { const v = b.dataset.v; S.state.settings.voice = v; call('set', { key: 'voice', value: v }); hush(); drawSettings(); if (v !== 'phone' && voiceItem('voice').installed) sayAloud(hello()).catch(toast); },
  girl: async b => { S.state.settings.girl = b.dataset.v; hush(); drawSettings(); await call('set', { key: 'girl', value: b.dataset.v }); if (voiceItem('voice').installed) sayAloud(hello()).catch(toast); else toast('Download the voice to hear her.'); },
  vgo: () => runWant(),
  vphone: () => { const m = voiceItem(S.want.id); if (downloading(m.transfer)) toast('The voice keeps downloading.'); runWant(true); },
  theme: b => { S.state.settings.theme = b.dataset.t; call('set', { key: 'theme', value: b.dataset.t }); theme(); document.querySelectorAll('.seg button').forEach(x => x.setAttribute('aria-checked', x === b)); },
  check: b => tryIt(async () => { b.disabled = true; b.textContent = 'Checking…'; try { const u = await checkUpdates(); toast(u.length ? 'An update is available.' : 'Your models are up to date.'); } finally { drawModels(); } }),
  wipe: () => confirmSheet('Delete all chats and pictures?', 'This can’t be undone. Your models and library stay.', 'Delete all', () => tryIt(async () => { await call('delete_all_chats'); S.chat = null; S.msgs = []; S.drafts = {}; toast('All chats and pictures deleted.'); })),
};
// The drawer is swapped out of history, so Back returns to the chat and not to an open drawer.
const leaveDrawer = v => go(v, !!view.drawer);

document.addEventListener('click', e => {
  const cite = e.target.closest('[data-src]');
  if (cite) { const id = +cite.closest('.msg').dataset.id; return ACT.source({ dataset: { id, n: cite.dataset.src } }); }
  const link = e.target.closest('[data-link]');
  if (link) { e.preventDefault(); return tryIt(() => openLink(link.dataset.link)); }
  const cc = e.target.closest('[data-copycode]');
  if (cc) { copyText(cc.closest('.code').querySelector('pre').textContent); cc.textContent = 'Copied'; setTimeout(() => { cc.textContent = 'Copy'; }, 1500); return; }
  const b = e.target.closest('[data-act]');
  if (b && !held) ACT[b.dataset.act]?.(b);
  held = false;
});
// Swipe right anywhere on a chat to pull the chat list in, swipe left to push it away. The list follows the finger.
let pull = null;
document.addEventListener('touchstart', e => {
  const t = e.touches[0]; pull = null;
  const onBar = e.target.closest('.vbar,.vmenu,.shell.full'); // the video's own controls
  if (e.touches.length > 1 || onBar || view.name !== 'chat' || $('dialog') || (!view.drawer && e.target.closest('.strip,.code,pre,table,input'))) return;
  pull = { x: t.clientX, y: t.clientY, at: Date.now(), on: false, open: !!view.drawer };
}, { passive: true });
document.addEventListener('touchmove', e => {
  if (!pull) return;
  const t = e.touches[0], dx = t.clientX - pull.x, dy = t.clientY - pull.y, L = $('#layer');
  if (!pull.on) {
    if (Math.abs(dy) > 14 && Math.abs(dy) > Math.abs(dx)) { pull = null; return; }
    if ((pull.open ? -dx : dx) < 14 || Math.abs(dx) < 1.5 * Math.abs(dy)) return;
    pull.on = true; clearTimeout(hold);
    if (!pull.open) { document.activeElement?.blur(); drawDrawer('peek'); }
    L.classList.add('drag');
  }
  const d = $('.drawer', L); if (!d) return;
  const w = d.offsetWidth, k = pull.k = Math.max(0, Math.min(1, (pull.open ? w + dx : dx) / w));
  d.style.transform = `translateX(${(k - 1) * 100}%)`; $('.scrim', L).style.opacity = k;
}, { passive: true });
for (const n of ['touchend', 'touchcancel']) document.addEventListener(n, () => {
  const p = pull; pull = null;
  if (!p?.on) return;
  const L = $('#layer'), quick = Date.now() - p.at < 260, open = quick ? !p.open : p.k > .45;
  L.classList.remove('drag');
  for (const x of [$('.drawer', L), $('.scrim', L)]) if (x) x.style.transform = x.style.opacity = '';
  held = true; setTimeout(() => { held = false; }, 60); // the finger was swiping, not tapping
  if (open && !p.open) { L.classList.add('in'); go({ ...view, drawer: true }); } else if (!open && p.open) back(); else if (!open) drawDrawer(false);
});
// press and hold a chat in the list to rename or delete it
let hold, held = false;
document.addEventListener('pointerdown', e => { const t = e.target.closest('.talk'); held = false; if (t) hold = setTimeout(() => { held = true; chatMenu(+t.dataset.id, t.dataset.title, !!t.dataset.pinned); }, 550); });
for (const n of ['pointerup', 'pointermove', 'pointercancel']) document.addEventListener(n, e => { if (n !== 'pointermove' || Math.abs(e.movementY) + Math.abs(e.movementX) > 3) clearTimeout(hold); });
document.addEventListener('contextmenu', e => { if (e.target.closest('.talk')) e.preventDefault(); });

// ---------- talking ----------
const styleNow = () => [...S.msgs].reverse().find(m => m.role === 'user' && m.meta.style)?.meta.style;
async function readOut(m) {
  S.saying = m.id;
  try { await sayAloud(m.text, styleNow()); } catch (e) { toast(e); S.talk = false; }
  if (S.saying === m.id) S.saying = null;
}
/** Hands-free: listen, answer aloud, listen again, until the microphone is tapped or nothing is said. */
async function talk() {
  if (!S.talk || S.busy) return;
  hush();
  const mic = () => $('.comp [data-act=talk]');
  mic()?.classList.add('hot');
  const t = $('#text');
  t.placeholder = 'Listening…';
  try {
    const said = await listenOnce(async p => { p = await call('roman', { text: p }); if ($('#text') && S.talk) { $('#text').value = p; grow(); } });
    if (said.trim() && $('#text')) { $('#text').value = await call('roman', { text: said }); grow(); if (S.talk) await send(); } else S.talk = false;
  } catch (e) { S.talk = false; toast(e); }
  mic()?.classList.remove('hot');
  if ($('#text')) $('#text').placeholder = askHint();
}

// ---------- photos of questions ----------
/** Shrinks the photo so reading it is quick, then puts the words it finds in the message box to check. */
async function addPhoto(f) {
  const slot = S.photo = { url: URL.createObjectURL(f), note: 'Reading your photo…', wait: true };
  drawComposer();
  try {
    const im = await createImageBitmap(f, { imageOrientation: 'from-image' });
    // small pictures are enlarged a little: the model reads them much better
    const shrink = (max, q, min = 0) => { const long = Math.max(im.width, im.height), k = long > max ? max / long : long < min ? Math.min(4, min / long) : 1; const c = Object.assign(document.createElement('canvas'), { width: Math.round(im.width * k), height: Math.round(im.height * k) }); const g = c.getContext('2d'); g.imageSmoothingQuality = 'high'; g.drawImage(im, 0, 0, c.width, c.height); return c.toDataURL('image/jpeg', q).split(',')[1]; };
    const eyes = S.state.models.advanced.installed; // Advanced looks at the photo itself; otherwise the phone picks out the words
    const [text, file] = await Promise.all([eyes ? '' : readPhoto(shrink(2000, .9)), call('add_photo', { data: shrink(1500, .85, 1300) })]);
    if (S.photo !== slot) return;
    const en = S.state.settings.lang === 'english';
    Object.assign(slot, { file, wait: false, note: eyes ? (en ? 'Say what to do, like “solve question 1”' : 'Batao kya karna hai, jaise “question 1 solve karo”') : text ? 'Check the words below, then send' : 'No text found. Type your question about it' });
    const t = $('#text');
    if (text && t) { t.value = (t.value.trim() ? t.value.trim() + '\n' : '') + text; grow(); t.focus(); }
  } catch (e) { if (S.photo === slot) S.photo = null; toast(typeof e === 'string' ? e : 'The photo could not be read.'); }
  drawComposer();
}
for (const id of ['photo', 'camera']) $('#' + id).addEventListener('change', e => { const f = e.target.files[0]; e.target.value = ''; if (f) addPhoto(f); });

$('#file').addEventListener('change', e => {
  const f = e.target.files[0], lib = e.target.dataset.lib; e.target.value = '';
  if (!f) return;
  if (f.size > 40e6) return toast('That file is too big. The limit is 40 MB.');
  const slot = { name: f.name };
  if (!lib) { S.docs.push(slot); drawComposer(); } else toast('Reading ' + f.name + '…');
  tryIt(async () => {
    try {
      const data = await new Promise((ok, no) => { const r = new FileReader(); r.onload = () => ok(r.result.split(',')[1] || ''); r.onerror = no; r.readAsDataURL(f); });
      const d = await call('add_doc', { name: f.name, data });
      slot.id = d.id;
      if (lib) { toast('Added to your library.'); drawLibrary(); }
    } catch (x) { S.docs = S.docs.filter(d => d !== slot); drawComposer(); throw x; }
    drawComposer();
  });
});

// ---------- start ----------
const dark = matchMedia('(prefers-color-scheme: dark)');
function theme() {
  const t = S.state?.settings.theme || 'system', d = t === 'dark' || (t === 'system' && dark.matches);
  document.documentElement.dataset.theme = d ? 'dark' : 'light';
  native('bars', { dark: d })?.catch?.(() => {});
}
dark.addEventListener('change', theme);

/** Keeps the screen on during downloads, so the phone doesn't pause them. */
function awake() { native('awake', { on: true })?.catch?.(() => {}); }
setInterval(() => {
  const m = S.state?.models; if (!m) return;
  const work = S.busy || [m.basic, m.advanced, ...m.image, ...m.chat, m.library, m.thinker, m.voice, ...m.old].filter(Boolean).some(x => ['get', 'check', 'index'].includes(x.transfer?.state));
  if (work !== S.awake) { S.awake = work; native('awake', { on: work })?.catch?.(() => {}); }
}, 2000);

const onWifi = () => navigator.connection?.type === 'wifi' || navigator.connection?.type === 'ethernet';
async function checkUpdates() { call('refresh_ads').then(loadAds).catch(() => {}); const u = await call('check_updates', { wifi: onWifi() }); localStorage.checked = Date.now(); return u; }
function dailyCheck() {
  const m = S.state.models;
  if (navigator.onLine && S.state.settings.auto_update !== 'off' && Date.now() - (localStorage.checked || 0) > 20 * 36e5) checkUpdates().catch(() => {});
}
window.addEventListener('online', dailyCheck);
// Ads need the internet: they come by themselves when the phone is online, and leave no gap when it isn't.
window.addEventListener('online', () => { if (agreed()) { startAds(); stripOn = null; adStrip(); } });
window.addEventListener('offline', () => { noCard(); adStrip(); });
document.addEventListener('visibilitychange', () => { if (!document.hidden && S.state) dailyCheck(); });

/** The built-in chat model sits packed inside the app; unpack it when there is no better one. */
async function starter() {
  S.state = await call('state');
  if (!S.state.unlocked && !S.state.models.starter.ready) { await native('starter'); S.state = await call('state'); }
  if (view.name === 'models') drawModels();
}

(async () => {
  S.state = await call('state');
  const unpacking = starter().catch(e => toast(e)); S.starting = unpacking;
  loadAds().catch(() => {});
  if (agreed()) startAds();
  S.films = new Set(S.state.films); S.busy = S.adopt = S.state.busy; // the page can restart while an answer is still being written
  theme(); textSize(sizeNow());
  history.replaceState({ name: 'chat' }, '');
  drawChat();
  if (agreed()) unpacking.then(chatPop);
  dailyCheck();
})().catch(e => { $('#app').innerHTML = `<div class="home"><h2>Wren couldn’t start</h2><p class="lead">${esc(e?.message || e)}</p></div>`; });
