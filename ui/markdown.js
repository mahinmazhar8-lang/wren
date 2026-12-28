// A small Markdown renderer. Everything is escaped first, so an answer can never add its own HTML.
const esc = s => String(s).replace(/[&<>"']/g, c => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;', "'": '&#39;' }[c]));

const SYMBOLS = { times: '×', cdot: '·', div: '÷', pm: '±', leq: '≤', le: '≤', geq: '≥', ge: '≥', neq: '≠', approx: '≈', infty: '∞', pi: 'π', alpha: 'α', beta: 'β', gamma: 'γ', theta: 'θ', lambda: 'λ', mu: 'μ', sigma: 'σ', Delta: 'Δ', rightarrow: '→', to: '→', degree: '°', circ: '°', sum: '∑', int: '∫', ldots: '…', dots: '…' };
const SUP = '⁰¹²³⁴⁵⁶⁷⁸⁹';
function maths(s) {
  for (let i = 0; i < 4; i++) s = s.replace(/\\d?frac\{([^{}]*)\}\{([^{}]*)\}/g, (_, a, b) => (/[+\- ]/.test(a.trim()) ? `(${a})` : a) + '/' + (/[+\- ]/.test(b.trim()) ? `(${b})` : b));
  return s.replace(/\\sqrt\{([^{}]*)\}/g, '√($1)').replace(/\\(?:text|mathrm|mathbf|boxed|left|right)\b\{?([^{}]*)\}?/g, '$1')
    .replace(/\\([A-Za-z]+)/g, (m, w) => SYMBOLS[w] ?? w).replace(/\^\{?(\d+)\}?/g, (_, d) => [...d].map(x => SUP[x]).join('')).replace(/_\{([^{}]*)\}/g, '$1').replace(/\\[,;! ]/g, ' ').replace(/[{}]/g, '');
}

function inline(s, sources) {
  const code = [];
  s = s.replace(/(`+)([\s\S]+?)\1/g, (_, t, c) => '\u0001' + (code.push(c.trim()) - 1) + '\u0002');
  s = s.replace(/\\\(([\s\S]+?)\\\)|\\\[([\s\S]+?)\\\]|\$\$([\s\S]+?)\$\$/g, (_, a, b, c) => maths(a ?? b ?? c));
  s = s.replace(/\$(?=[^\s$])([^$\n]*[\\^_=][^$\n]*)\$/g, (_, a) => maths(a));
  s = esc(s)
    .replace(/\[([^\]\n]+)\]\((https?:[^\s)]+)\)/g, '<a href="#" data-link="$2">$1</a>')
    .replace(/\*\*(?=\S)([\s\S]+?)\*\*/g, '<b>$1</b>').replace(/__(?=\S)([\s\S]+?)__/g, '<b>$1</b>')
    .replace(/(^|[^\w*])\*(?=[^\s*])([^*\n]+?)\*(?!\w)/g, '$1<i>$2</i>').replace(/(^|[^\w])_(?=[^\s_])([^_\n]+?)_(?!\w)/g, '$1<i>$2</i>')
    .replace(/~~(.+?)~~/g, '<s>$1</s>');
  if (sources?.length) s = s.replace(/\s?\[(\d(?:\s?,\s?\d)*)\]/g, (m, l) => {
    const ns = l.split(',').map(Number).filter(n => sources.some(x => x.n === n));
    return ns.length ? ns.map(n => `<button class="cite" data-src="${n}" aria-label="Source ${n}">${n}</button>`).join('') : '';
  });
  return s.replace(/\u0001(\d+)\u0002/g, (_, i) => `<code>${esc(code[i])}</code>`);
}

function markdown(text, sources) {
  const L = text.replace(/\r/g, '').split('\n'), out = [];
  const I = s => inline(s, sources);
  let i = 0;
  const item = /^(\s*)([-*+•]|\d{1,3}[.)])\s+(.*)$/;
  function list(indent) {
    const ordered = /\d/.test(L[i].match(item)[2]), start = parseInt(L[i].match(item)[2]) || 1;
    let h = ordered ? `<ol start="${start}">` : '<ul>';
    while (i < L.length) {
      const m = L[i].match(item);
      if (!m) {
        // a blank line between items does not end the list
        if (!L[i].trim() && L[i + 1]?.match(item) && L[i + 1].match(item)[1].length >= indent) { i++; continue; }
        break;
      }
      if (m[1].length < indent || (m[1].length <= indent + 1 && /\d/.test(m[2]) !== ordered)) break;
      let body = m[3]; i++;
      while (i < L.length && L[i].trim() && !L[i].match(item) && /^\s{2,}/.test(L[i]) && !/^\s*```/.test(L[i])) body += '\n' + L[i++].trim();
      let sub = '';
      const nx = L[i]?.match(item);
      if (nx && nx[1].length > indent + 1) sub = list(nx[1].length);
      h += `<li>${I(body).replace(/\n/g, '<br>')}${sub}</li>`;
    }
    return h + (ordered ? '</ol>' : '</ul>');
  }
  while (i < L.length) {
    const l = L[i];
    let m;
    if (!l.trim()) { i++; continue; }
    if ((m = l.match(/^\s*```\s*([\w+#.-]*)/))) {
      const code = []; i++;
      while (i < L.length && !/^\s*```/.test(L[i])) code.push(L[i++]);
      i++;
      out.push(`<div class="code"><div class="codebar"><span>${esc(m[1] || 'code')}</span><button data-copycode>Copy</button></div><pre><code>${esc(code.join('\n'))}</code></pre></div>`);
    } else if ((m = l.match(/^\s{0,3}(#{1,6})\s+(.*?)#*\s*$/))) { out.push(`<h3>${I(m[2])}</h3>`); i++; }
    else if (/^\s*([-*_])(\s*\1){2,}\s*$/.test(l)) { out.push('<hr>'); i++; }
    else if (/^\s*>/.test(l)) {
      const q = []; while (i < L.length && /^\s*>/.test(L[i])) q.push(L[i++].replace(/^\s*>\s?/, ''));
      out.push(`<blockquote>${markdown(q.join('\n'), sources)}</blockquote>`);
    } else if (l.includes('|') && /^\s*\|?\s*:?-{2,}:?\s*(\|\s*:?-{2,}:?\s*)*\|?\s*$/.test(L[i + 1] || '')) {
      const cells = r => r.trim().replace(/^\||\|$/g, '').split('|').map(c => c.trim());
      const head = cells(l); i += 2; const rows = [];
      while (i < L.length && L[i].includes('|')) rows.push(cells(L[i++]));
      out.push(`<div class="table"><table><tr>${head.map(c => `<th>${I(c)}</th>`).join('')}</tr>${rows.map(r => `<tr>${r.map(c => `<td>${I(c)}</td>`).join('')}</tr>`).join('')}</table></div>`);
    } else if (l.match(item)) out.push(list(l.match(item)[1].length));
    else {
      const p = [];
      do p.push(L[i++]); while (i < L.length && L[i].trim() && !/^\s*(```|#{1,6}\s|>)/.test(L[i]) && !L[i].match(item));
      out.push(`<p dir="auto">${I(p.join('\n')).replace(/\n/g, '<br>')}</p>`);
    }
  }
  return out.join('');
}
if (typeof module !== 'undefined') module.exports = { markdown, maths };
