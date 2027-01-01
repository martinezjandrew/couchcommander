const $ = (s) => document.querySelector(s), all = (s) => [...document.querySelectorAll(s)];
let ws, state = { apps: [], inputs: [], devices: [] }, retry = 300, quiet, keyboardOn = false, boxFor = null;

const saved = {
  get token() { try { return localStorage.token; } catch { return null; } },
  set token(t) { try { localStorage.token = t; } catch {} },
};
const send = (type, more) => ws?.readyState === 1 && ws.send(JSON.stringify({ type, ...more }));
const view = (v) => { document.body.dataset.view = v; };

function toast(text, bad) {
  clearTimeout(quiet);
  $('#toast').textContent = text;
  $('#toast').className = bad ? 'show bad' : 'show';
  quiet = setTimeout(() => $('#toast').classList.remove('show'), bad ? 5000 : 1800);
}

// ── connection ──
function connect() {
  if (ws && ws.readyState < 2) return;
  ws = new WebSocket(`ws://${location.host}/ws`);
  ws.onopen = () => { retry = 300; send('hello', { token: saved.token }); };
  ws.onmessage = (e) => { const m = JSON.parse(e.data); on[m.type]?.(m); };
  ws.onclose = () => {
    stopHolding();
    $('#waiting').textContent = "Can't reach the TV. Is it on, and is this phone on the same Wi-Fi?";
    view('wait');
    setTimeout(connect, retry);
    retry = Math.min(retry * 2, 3000);
  };
}
document.addEventListener('visibilitychange', () => { if (!document.hidden) connect(); else stopHolding(); });

const on = {
  pair() { view('pair'); $('#code').focus(); },
  wrong(m) { $('#wrong').textContent = m.text; $('#code').value = ''; $('#code').focus(); },
  token(m) { saved.token = m.token; $('#wrong').textContent = ''; $('#code').blur(); },
  welcome() { view('remote'); },
  notice(m) {
    const inForm = saving && m.bad && !$('[data-pane=app]').hidden;
    if (m.bad) saving = false;
    if (inForm) $('#appwrong').textContent = m.text; else toast(m.text, m.bad);
  },
  heard,
  state(m) {
    state = m; draw();
    if (saving) { saving = false; pane('list'); }
  },
};
$('#code').oninput = (e) => {
  e.target.value = e.target.value.replace(/\D/g, '');
  if (e.target.value.length === 4) send('code', { code: e.target.value });
};

// ── what's on the TV ──
const make = (tag, text = '') => Object.assign(document.createElement(tag), { textContent: text });
function draw() {
  $('#where').textContent = state.hub ? 'On the TV' : 'The hub is not running';
  $('#on').textContent = state.hub ? state.on : 'Keys still work';
  document.documentElement.style.setProperty('--c', state.color || '#4a4441');
  const quick = state.quick || [];
  if ($('#quick').dataset.names !== quick.join('|')) {
    $('#quick').dataset.names = quick.join('|');
    $('#quick').hidden = !quick.length;
    document.body.classList.toggle('offers', !!quick.length);
    $('#quick').replaceChildren(...quick.map((name) => {
      const b = make('button', name);
      b.onclick = () => { send('quick', { name }); navigator.vibrate?.(8); };
      return b;
    }));
  }
  const watching = state.watching || [];
  drawWatched(watching);
  const names = JSON.stringify([state.apps, !!watching.length]);
  if ($('#apps').dataset.names !== names) {
    $('#apps').dataset.names = names;
    $('#apps').replaceChildren(...(watching.length ? [Object.assign(make('button', 'Continue watching'), { id: 'more-tv', onclick: () => { $('#watched').hidden = false; } })] : []), ...state.apps.map((a) => {
      const b = document.createElement('button');
      b.textContent = a.name;
      b.style.setProperty('--app', a.color || '#3a3a3a');
      b.onclick = () => { send('open', { app: a.name }); toast(`${a.input ? 'Switching to' : 'Opening'} ${a.name}`); };
      return b;
    }), $('#apps').edit ??= Object.assign(make('button', 'Edit'), { id: 'editapps', onclick: () => { pane('list'); $('#edit').hidden = false; } }));
    if (!$('#edit').hidden) drawList();
  }
  all('#apps button').forEach((b) => b.classList.toggle('on', b.textContent === state.on));
  $('#more').hidden = !state.inputs.length && !state.devices.length;
  $('#inputlist').replaceChildren(...state.inputs.map((i) => {
    const b = make('button', i.name);
    b.setAttribute('aria-pressed', i.on);
    b.onclick = () => send('input', { n: i.n });
    return b;
  }));
  $('#devices').replaceChildren(...state.devices.flatMap((d) => {
    if (d.online && !d.buttons.length) return [];
    const buttons = make('div');
    buttons.append(...d.buttons.map((name) => {
      const b = make('button', name);
      b.onclick = () => { send('press', { device: d.name, button: name }); navigator.vibrate?.(8); };
      return b;
    }));
    return [make('h2', d.online ? d.name : `${d.name} isn't answering`), buttons];
  }));
  // A text box was picked on the TV: bring up the keyboard, once per box.
  const box = state.editing;
  if (box && box.id !== boxFor) { boxFor = box.id; if ($('#saying').hidden) showTyping(true); }
  if (!box && boxFor !== null) { boxFor = null; if (!keyboardOn) showTyping(false); }
}

// ── keys: act on touch, repeat while held ──
let held, timer;
const REPEATS = ['up', 'down', 'left', 'right', 'volume_up', 'volume_down'];
function press(b) {
  const key = b.dataset.key;
  send('key', { key });
  navigator.vibrate?.(8);
  if (key === 'home') toast('Home');
}
function stopHolding() { clearTimeout(timer); held?.classList.remove('down'); held = null; }
all('[data-key]').forEach((b) => {
  b.onpointerdown = (e) => {
    if (e.button) return;
    e.preventDefault();
    stopHolding();
    held = b; b.classList.add('down');
    press(b);
    if (REPEATS.includes(b.dataset.key)) {
      const again = () => { press(b); timer = setTimeout(again, 110); };
      timer = setTimeout(again, 420);
    }
  };
  b.onclick = (e) => { if (e.detail === 0) press(b); };      // screen readers and real keyboards
});
['pointerup', 'pointercancel', 'blur'].forEach((t) => addEventListener(t, stopHolding));
addEventListener('contextmenu', (e) => { if (!e.target.closest('input')) e.preventDefault(); });

// ── typing ──
function showTyping(yes) {
  const box = $('#box'), field = state.editing;
  $('#typing').hidden = !yes;
  if (!yes) { box.blur(); return; }
  $('#boxlabel').textContent = field?.label || 'Type on the TV';
  box.type = field?.password ? 'password' : 'text';
  box.value = field?.password ? '' : field?.value || '';
  typed = box.value;
  box.focus();
}
$('#keyboard').onclick = () => {
  keyboardOn = !keyboardOn;
  $('#keyboard').setAttribute('aria-pressed', keyboardOn);
  showTyping(keyboardOn);
};
$('#shut').onclick = () => {
  keyboardOn = false;
  $('#keyboard').setAttribute('aria-pressed', false);
  showTyping(false);
};
// Live either way. With a text box selected on the TV, send all of it, so fixes
// and autocorrect come out right. Without one (another program, say), press the
// keys that turn what was there into what is there now.
let typed = '';
$('#box').oninput = (e) => {
  const now = e.target.value;
  if (state.editing) send('text', { text: now });
  else {
    let same = 0;
    while (same < now.length && now[same] === typed[same]) same++;
    for (let i = same; i < typed.length; i++) send('key', { key: 'backspace' });
    if (now.length > same) send('type', { text: now.slice(same) });
  }
  typed = now;
};
$('#typing').onsubmit = (e) => {
  e.preventDefault();
  send('key', { key: 'ok' });
  $('#shut').onclick();
};

// ── mouse ──
$('#mouse').onclick = () => {
  const yes = $('#pad').hidden;
  $('#pad').hidden = !yes; $('#ring').hidden = yes; $('#strip').hidden = yes;
  $('#mouse').setAttribute('aria-pressed', yes);
};
const fingers = new Map();
let moved = 0, most = 0, since = 0, wheel = 0, dx = 0, dy = 0, queued = false;
const pad = $('#pad');
pad.onpointerdown = (e) => {
  pad.setPointerCapture(e.pointerId);
  if (!fingers.size) { moved = 0; most = 0; since = Date.now(); }
  fingers.set(e.pointerId, [e.clientX, e.clientY]);
  most = Math.max(most, fingers.size);
};
pad.onpointermove = (e) => {
  const last = fingers.get(e.pointerId);
  if (!last) return;
  const x = e.clientX - last[0], y = e.clientY - last[1];
  fingers.set(e.pointerId, [e.clientX, e.clientY]);
  moved += Math.abs(x) + Math.abs(y);
  if (fingers.size > 1) {
    wheel -= y / fingers.size;
    const steps = Math.trunc(wheel / 18);
    if (steps) { wheel -= steps * 18; send('scroll', { steps }); }
    return;
  }
  const speed = 1.6 + Math.min(2.4, Math.hypot(x, y) / 8);   // faster drags go further
  dx += x * speed; dy += y * speed;
  if (!queued) {
    queued = true;
    requestAnimationFrame(() => {
      queued = false;
      const mx = Math.trunc(dx), my = Math.trunc(dy);
      dx -= mx; dy -= my;
      if (mx || my) send('move', { dx: mx, dy: my });
    });
  }
};
pad.onpointerup = pad.onpointercancel = (e) => {
  fingers.delete(e.pointerId);
  if (!fingers.size && e.type === 'pointerup' && moved < 10 && Date.now() - since < 350)
    send('click', { button: most > 1 ? 'right' : 'left' });
};

// ── editing apps ──
// The hub gets the whole list each time, checks it and sends it back. `was` is
// how it knows which tile is which after a rename.
const COLORS = {
  Red: '#9c1019', Orange: '#9a5210', Gold: '#6b5a10', Green: '#1b7440',
  Teal: '#0a6794', Blue: '#143a86', Purple: '#4a2d8f', Gray: '#3a3a3a',
};
let saving = false, chosen = {}, catalog = [];
const current = () => state.apps.map((a) => ({ was: a.name, name: a.name, color: a.color, url: a.url, input: a.input }));
function save(apps) { saving = true; send('apps', { apps }); }
function pane(name) {
  all('[data-pane]').forEach((p) => { p.hidden = p.dataset.pane !== name; });
  $('#appwrong').textContent = '';
  $('#edit').scrollTop = 0;
  if (name === 'list') drawList();
  if (name === 'add') drawCatalog();
}
function drawList() {
  $('#list').replaceChildren(...state.apps.map((a, i) => {
    const row = make('li'), name = make('button', a.name);
    name.style.setProperty('--app', a.color || '#3a3a3a');
    name.setAttribute('aria-label', `Change ${a.name}`);
    name.onclick = () => showApp({ ...current()[i] });
    const mover = (label, by) => {
      const b = make('button');
      b.className = by < 0 ? 'up' : 'dn';
      b.append(make('i'));
      b.setAttribute('aria-label', `Move ${a.name} ${label}`);
      b.disabled = !state.apps[i + by];
      b.onclick = () => {
        const apps = current();
        [apps[i], apps[i + by]] = [apps[i + by], apps[i]];
        send('apps', { apps });
      };
      return b;
    };
    row.append(name, mover('up', -1), mover('down', 1));
    return row;
  }));
}
async function drawCatalog() {
  if (!catalog.length) catalog = await fetch('/web/catalog.json').then((r) => r.json()).catch(() => []);
  const have = state.apps.map((a) => a.name.toLowerCase());
  $('#catalog').replaceChildren(...catalog.filter((a) => !have.includes(a.name.toLowerCase())).map((a) => {
    const b = make('button', a.name);
    b.style.setProperty('--app', a.color);
    b.onclick = () => { save([...current(), { ...a, was: a.starter ? a.name : null }]); toast(`Added ${a.name}`); };
    return b;
  }));
  $('#addinput').hidden = !state.inputs.length;
}
// A row of buttons to pick one from
function choices(box, options, picked, pick) {
  box.replaceChildren(...options.map(({ value, label, color }) => {
    const b = make('button', color ? '' : label);
    b.type = 'button';
    if (color) { b.style.background = color; b.setAttribute('aria-label', label); }
    b.setAttribute('aria-pressed', value === picked);
    b.onclick = () => { pick(value); choices(box, options, value, pick); };
    return b;
  }));
}
function showApp(app) {
  chosen = app;
  const isInput = app.input != null, isSite = !isInput && app.url != null;
  pane('app');
  $('#apphead').textContent = app.was ? app.was : isInput ? 'Add an input' : 'Add a website';
  $('#appname').value = app.name;
  $('#appurl').value = app.url || '';
  $('#appurl').required = isSite;
  $('#siterow').hidden = !isSite;
  $('#inputrow').hidden = !isInput;
  $('#removeapp').hidden = !app.was;
  const inputs = [1, 2, 3, 4, 5].map((n) => ({ value: n, label: `${n}` }));
  choices($('#appinput'), inputs, app.input, (n) => { chosen.input = n; });
  const colors = Object.entries(COLORS).map(([label, color]) => ({ value: color, label, color }));
  if (app.color && !Object.values(COLORS).includes(app.color)) colors.unshift({ value: app.color, label: 'Its own color', color: app.color });
  choices($('#colors'), colors, app.color, (c) => { chosen.color = c; });
}
$('[data-pane=app]').onsubmit = (e) => {
  e.preventDefault();
  $('#appwrong').textContent = '';
  const app = { ...chosen, name: $('#appname').value };
  if (app.url != null) app.url = $('#appurl').value;
  document.activeElement?.blur();
  const apps = current();
  save(app.was ? apps.map((a) => (a.was === app.was ? app : a)) : [...apps, app]);
};
$('#removeapp').onclick = () => {
  save(current().filter((a) => a.was !== chosen.was));
};
$('#addapp').onclick = () => pane('add');
$('#addsite').onclick = () => showApp({ was: null, name: '', color: '#3a3a3a', url: '' });
$('#addinput').onclick = () => showApp({ was: null, name: '', color: '#9a5210', input: 2 });
all('[data-to]').forEach((b) => { b.onclick = () => pane(b.dataset.to); });
all('[data-shut]').forEach((b) => { b.onclick = () => { $('#edit').hidden = true; }; });

// ── continue watching ──
function drawWatched(list) {
  $('#remember').textContent = state.history ? 'Remember what I watch: on' : 'Remember what I watch: off';
  $('#remember').setAttribute('aria-pressed', !!state.history);
  if (!list.length) $('#watched').hidden = true;
  const now = JSON.stringify(list);
  if ($('#unfinished').dataset.now === now) return;
  $('#unfinished').dataset.now = now;
  $('#unfinished').replaceChildren(...list.map((w) => {
    const row = make('li'), go = make('button'), text = make('span'), bar = make('i'), drop = make('button', '×');
    text.append(make('b', w.title), make('small', [w.on, w.detail].filter((t) => t && t !== w.title).join(' · ')));
    bar.style.width = `${w.progress * 100}%`;
    go.style.setProperty('--app', w.color || '#3a3a3a');
    go.append(text, bar);
    go.onclick = () => { send('resume', { id: w.id }); toast(`Opening ${w.title}`); $('#watched').hidden = true; };
    drop.setAttribute('aria-label', `Forget ${w.title}`);
    drop.onclick = () => send('forget', { id: w.id });
    row.append(go, drop);
    return row;
  }));
}
$('#forgetall').onclick = () => send('forget', { id: null });
$('#shutwatched').onclick = () => { $('#watched').hidden = true; };
$('#remember').onclick = () => send('history', { on: !state.history });

// ── saying things ──
// The keyboard's microphone types whole words at once. When that stops for a
// moment the sentence is over. Someone typing letters has to press Send.
const words = $('#words');
let pause, dictated = false, spoken = '';
function tell(text) {
  clearTimeout(pause);
  dictated = false;
  if (!text.trim()) return;
  $('#choices').replaceChildren();
  $('#heard').textContent = 'One moment';
  $('#heard').classList.remove('bad');
  send('say', { text });
}
function heard(m) {
  if ($('#saying').hidden) return;
  $('#heard').textContent = m.text;
  $('#heard').classList.toggle('bad', !m.ok);
  $('#choices').replaceChildren(...m.choices.map((c) => {
    const b = make('button', c.label);
    b.type = 'button';
    b.onclick = () => tell(c.say);
    return b;
  }));
  // What went wrong stays, to fix a word and try again
  if (m.ok) words.value = spoken = '';
}
words.oninput = () => {
  clearTimeout(pause);
  if (words.value.length - spoken.length > 1) dictated = true;
  spoken = words.value;
  if (dictated && spoken.trim()) pause = setTimeout(() => tell(words.value), 1500);
};
$('#saying').onsubmit = (e) => { e.preventDefault(); tell(words.value); };
$('#talk').onclick = () => {
  $('#shut').onclick();
  $('#heard').textContent = 'Tap the microphone on your keyboard, or type';
  $('#heard').classList.remove('bad');
  $('#choices').replaceChildren();
  words.value = spoken = '';
  $('#saying').hidden = false;
  words.focus();
};
$('#hush').onclick = () => { clearTimeout(pause); $('#saying').hidden = true; words.blur(); };

// ── scroll strip ──
// Like a scroll bar: drag down to go down. Let go while moving and it runs on.
const strip = $('#strip'), grip = $('#strip i');
let from = null, pull = 0, speed = 0, sending = false, running;
function glide(px) {
  pull += px / 170;                                      // a thumb's length is about a screen
  if (sending) return;
  sending = true;
  setTimeout(() => { sending = false; if (Math.abs(pull) > .002) send('glide', { by: Math.round(pull * 1000) / 1000 }); pull = 0; }, 33);
}
strip.onpointerdown = (e) => {
  strip.setPointerCapture(e.pointerId);
  cancelAnimationFrame(running);
  from = e.clientY; speed = 0;
  strip.classList.add('down');
};
strip.onpointermove = (e) => {
  if (from === null) return;
  const dy = e.clientY - from;
  from = e.clientY;
  speed = speed * .6 + dy * .4;
  glide(dy);
  const box = strip.getBoundingClientRect(), at = Math.max(26, Math.min(box.height - 26, e.clientY - box.top));
  grip.style.top = `${at}px`;
};
strip.onpointerup = strip.onpointercancel = () => {
  if (from === null) return;
  from = null;
  strip.classList.remove('down');
  grip.style.top = '';
  const run = () => { speed *= .94; if (Math.abs(speed) < .6) return; glide(speed); running = requestAnimationFrame(run); };
  if (Math.abs(speed) > 4) run();
};

// ── inputs ──
$('#more').onclick = () => { $('#inputs').hidden = false; };
$('#done').onclick = () => { $('#inputs').hidden = true; };

connect();
