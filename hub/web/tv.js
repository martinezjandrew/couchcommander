/* The TV home screen. Its tiles are the hub's apps.json. */
const $ = (s) => document.querySelector(s);
const tiles = $('#tiles'), line = $('#line');
let apps = [], quiet;

const tick = () => {
  const now = new Date();
  $('#clock').textContent = now.toLocaleTimeString('en-US', { hour: 'numeric', minute: '2-digit' });
  $('#date').textContent = now.toLocaleDateString('en-US', { weekday: 'long', month: 'long', day: 'numeric' });
};
tick(); setInterval(tick, 1000);

function say(text, bad, ms) {
  clearTimeout(quiet);
  line.textContent = text;
  line.classList.toggle('bad', !!bad);
  if (ms) quiet = setTimeout(() => say(note()), ms);
}
const note = () => apps[document.activeElement?.dataset?.i]?.note || '';

/* The hub does the opening. It answers only if something goes wrong. */
let hub;
function connect() {
  hub = new WebSocket(`ws://${location.host}/ws/tv`);
  hub.onmessage = (e) => {
    const m = JSON.parse(e.data);
    if (m.type === 'notice') say(m.text, m.bad, 8000);
    if (m.type === 'apps') load();        // someone changed them on a phone
    if (m.type === 'remote') {            // no phone yet: show where to get the remote
      $('#scan').hidden = m.paired;
      $('#qr').src = `/qr.svg?${encodeURIComponent(m.url)}`;
      $('#address').textContent = m.url.replace('http://', '');
    }
  };
  hub.onclose = () => setTimeout(connect, 1500);
}
connect();

function open(app) {
  if (hub.readyState !== 1) return say('The hub is not running', true, 8000);
  hub.send(JSON.stringify({ type: 'open', app: app.name }));
  say(app.input ? `Switching to ${app.name}…` : `Opening ${app.name}…`, false, 6000);
}

function draw() {
  tiles.replaceChildren();
  apps.forEach((app, i) => {
    const web = /^https?:\/\//.test(app.url || '');
    const el = document.createElement(web ? 'a' : 'button');
    if (web) el.href = app.url; else el.onclick = () => open(app);
    el.className = 'tile';
    el.dataset.i = i;
    el.style.setProperty('--c', app.color || '#3a3a3a');
    el.append(Object.assign(document.createElement('b'), { textContent: app.name }));
    if (app.input) el.append(Object.assign(document.createElement('small'), { textContent: 'HDMI ' + app.input }));
    el.onmousemove = (e) => {
      if ((e.movementX || e.movementY) && document.activeElement !== el) el.focus({ preventScroll: true });
    };
    el.onfocus = () => {
      document.documentElement.style.setProperty('--lit', app.color || '#3a3a3a');
      el.scrollIntoView({ block: 'nearest' });
      say(note());
      try { localStorage.last = app.name; } catch {}
    };
    tiles.append(el);
  });
  let last; try { last = localStorage.last; } catch {}
  (tiles.children[apps.findIndex((a) => a.name === last)] || tiles.firstElementChild)?.focus();
}

/* Arrow keys: the nearest tile in that direction. */
const DIR = { ArrowLeft: [-1, 0], ArrowRight: [1, 0], ArrowUp: [0, -1], ArrowDown: [0, 1] };
addEventListener('keydown', (e) => {
  document.body.classList.remove('mouse');
  const d = DIR[e.key];
  if (!d || e.altKey || e.ctrlKey || e.metaKey) return;
  e.preventDefault();
  const all = [...tiles.children];
  const from = document.activeElement;
  if (!all.includes(from)) return all[0]?.focus();
  const mid = (el) => [el.offsetLeft + el.offsetWidth / 2, el.offsetTop + el.offsetHeight / 2];
  const [x, y] = mid(from);
  let best, score = Infinity;
  for (const el of all) {
    const [ex, ey] = mid(el);
    const along = (ex - x) * d[0] + (ey - y) * d[1];
    const across = Math.abs((ex - x) * d[1]) + Math.abs((ey - y) * d[0]);
    if (along > 5 && (d[0] ? across < 5 : true) && along + across * 3 < score) { best = el; score = along + across * 3; }
  }
  best?.focus();
});
/* No pointer on the TV until someone moves the mouse. */
addEventListener('mousemove', (e) => { if (e.movementX || e.movementY) document.body.classList.add('mouse'); });
/* A page brought back by the browser's Back button can lose its focus. */
addEventListener('pageshow', () => { if (apps.length && !tiles.contains(document.activeElement)) tiles.firstElementChild.focus(); });

function load() {
  fetch('/data').then((r) => r.json()).then((c) => {
    if (c.error) return say(c.error, true);
    apps = c.apps; draw();
  }).catch(() => say('The hub is not running', true));
}
load();
