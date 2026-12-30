/* The add-on's line to the hub: tells it what the TV is showing, and does what
   it asks. Pages themselves never get near this connection. */
const HUB = 'http://localhost:8090';
let hub, code = null, boxes = 0, editing = null;
const quick = new Map();     // tab → frame → buttons that page offers

const say = (m) => hub?.readyState === 1 && hub.send(JSON.stringify(m));
const current = async () => (await browser.tabs.query({ active: true, lastFocusedWindow: true }))[0]
  || (await browser.tabs.query({ active: true }))[0];
const toPage = async (m, frameId) => {
  const tab = await current();
  if (tab) return browser.tabs.sendMessage(tab.id, m, frameId === undefined ? {} : { frameId }).catch(() => {});
};

async function report() {
  const tab = await current();
  if (!tab) return;
  const url = new URL(tab.url || 'about:blank');
  const home = url.origin === HUB;
  if (editing && editing.tab !== tab.id) editing = null;
  say({ type: 'page', host: home ? '' : url.hostname, title: home ? '' : tab.title, editing: editing?.box || null,
    quick: home ? [] : [...quick.get(tab.id)?.values() || []].flat().slice(0, 6) });
}

/* Makes every site as wide as its skin says, so text can be read from the
   couch on a 1080p and on a 4K screen alike. The home screen sizes itself. */
async function fit(tab) {
  if (!/^https?:/.test(tab.url || '')) return;
  const url = new URL(tab.url);
  const was = await browser.tabs.getZoom(tab.id);
  const wide = url.origin === HUB ? tab.width : skinFor(url.hostname, url.pathname)?.width || 1280;
  const zoom = Math.round(Math.min(3, Math.max(1, tab.width / wide)) * 20) / 20;
  if (Math.abs(zoom - was) > .03) await browser.tabs.setZoom(tab.id, zoom);
}

const does = {
  async go({ url }) {
    const tab = await current();
    if (tab) await browser.tabs.update(tab.id, { url, active: true });
    else await browser.tabs.create({ url });
    const win = await browser.windows.getLastFocused();
    browser.windows.update(win.id, { focused: true });
  },
  async play() {
    if (!await toPage({ type: 'play' }, 0)) say({ type: 'unplayed' });
  },
  text({ text }) { if (editing) browser.tabs.sendMessage(editing.tab, { type: 'text', text }, { frameId: editing.frame }); },
  glide({ by }) { toPage({ type: 'glide', by }, 0); },
  async quick({ name }) {
    const tab = await current();
    for (const [frameId, names] of quick.get(tab?.id) || []) if (names.includes(name)) return toPage({ type: 'quick', name }, frameId);
  },
  code(m) { code = m.code; toPage({ type: 'code', code }, 0); },
};

function connect() {
  hub = new WebSocket(HUB.replace('http', 'ws') + '/ws/tv');
  hub.onopen = report;
  hub.onmessage = (e) => { const m = JSON.parse(e.data); does[m.type]?.(m); };
  hub.onclose = () => setTimeout(connect, 1500);
}
connect();

browser.runtime.onMessage.addListener(async (m, { tab, frameId }) => {
  if (m === 'close') {                    // Back, on a page a site opened in its own tab
    if ((await browser.tabs.query({ windowId: tab.windowId })).length > 1) browser.tabs.remove(tab.id);
  } else if (m === 'code?') {
    return code;
  } else if (m.type === 'quick') {
    if (!quick.has(tab.id)) quick.set(tab.id, new Map());
    quick.get(tab.id).set(frameId, m.names);
    report();
  } else if (m.type === 'editing') {
    if (m.box) editing = { tab: tab.id, frame: frameId, box: { ...m.box, id: ++boxes } };
    else if (editing?.tab === tab.id && editing.frame === frameId) editing = null;
    report();
  }
});
browser.tabs.onActivated.addListener(report);
browser.tabs.onRemoved.addListener((id) => { quick.delete(id); report(); });
browser.tabs.onUpdated.addListener((id, change, tab) => {
  if (change.status === 'loading') quick.delete(id);
  if (change.url || change.status) fit(tab).catch(() => {});
  if (change.status === 'loading' && editing?.tab === id) editing = null;
  if (change.url || change.title || change.status === 'loading') report();
});
