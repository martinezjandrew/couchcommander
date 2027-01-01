/* Reads what a page is playing, for Continue watching, and what is on it, for
   Claude. Where a service keeps its titles is in skins.js. */
function* texts(el) {
  const walk = document.createTreeWalker(el, NodeFilter.SHOW_TEXT);
  while (walk.nextNode()) {
    const text = walk.currentNode.data.replace(/\s+/g, ' ').trim();
    if (text && !walk.currentNode.parentElement?.closest('style,script')) yield text;
  }
}

/* "(3) Watch Dune | Netflix" is Dune. */
function cleanTitle(title, service = '') {
  const plain = (s) => s.toLowerCase().replace(/[^a-z0-9]/g, '');
  return title.replace(/^\(\d+\)\s*/, '').split(/\s+[|–—•·-]\s+|\s*\|\s*/)
    .filter((part) => part && plain(part) !== plain(service) && plain(part) !== plain(location.hostname.split('.').at(-2) || ''))
    .join(' - ').replace(/^(watch|stream)\s+/i, '').trim();
}

/* `find` looks things up the way the service's skin needs it. */
function nowPlaying(skin, find) {
  const read = (selectors = []) => {
    for (const s of selectors) for (const el of find(s)) { const parts = [...texts(el)]; if (parts.length) return parts; }
    return [];
  };
  const media = navigator.mediaSession?.metadata;
  const [shown, ...rest] = read(skin?.title);
  const title = [shown, media?.title, document.title].map((t) => cleanTitle(t || '', skin?.name)).find(Boolean) || '';
  const detail = read(skin?.episode).join(' ') || rest.join(' ') || (shown ? '' : media?.artist || media?.album || '');
  const picture = [...media?.artwork || []].sort((a, b) => parseInt(b.sizes) - parseInt(a.sizes))[0]?.src
    || document.querySelector('meta[property="og:image"]')?.content || '';
  return { title, detail, picture, certain: !!(shown || media?.title) };
}

/* The page in words, so Claude can see why something doesn't work here. */
function describe(skin, find, things, highlighted, video, search) {
  const short = (s, n = 90) => (s || '').replace(/\s+/g, ' ').trim().slice(0, n);
  const marks = (el) => Object.fromEntries([...el.attributes]
    .filter((a) => /^(id|class|role|type|aria-label|placeholder|title|data-(test.*|uia|t|a-target|automation.*))$/.test(a.name))
    .map((a) => [a.name, short(a.value)]));
  const about = (el) => ({ tag: el.tagName.toLowerCase(), says: short(el.innerText || el.textContent), ...marks(el) });
  const html = (el) => {
    const copy = el.cloneNode(true);
    for (const x of [copy, ...copy.querySelectorAll('*')]) {
      if (x.matches('script,style,noscript')) { x === copy || x.remove(); continue; }
      // Nothing anyone typed, and none of the secrets sites keep in forms and links
      if (x.matches('input,textarea')) { x.removeAttribute('value'); x.textContent = ''; }
      for (const a of ['href', 'src', 'srcset', 'content', 'style', 'd', 'nonce', 'action']) if (x.hasAttribute(a)) x.setAttribute(a, x.getAttribute(a).split(/[?#]/)[0].slice(0, 80));
    }
    return copy.outerHTML.slice(0, 3000);
  };
  const page = {
    address: location.origin + location.pathname, title: document.title, skin: skin?.name || null,
    headings: [...find('h1,h2,h3,[role=heading]')].map((h) => short(h.textContent)).filter(Boolean).slice(0, 20),
    highlighted: highlighted ? about(highlighted) : null,
    can_press: things.slice(0, 60).map(about),
  };
  if (video) {
    const media = navigator.mediaSession?.metadata;
    page.video = { paused: video.paused, position: Math.round(video.currentTime), length: Math.round(video.duration) || null,
      understood_as: nowPlaying(skin, find),
      media_session: media && { title: media.title, artist: media.artist, album: media.album },
      skin_title: (skin?.title || []).map((s) => [s, find(s).length]) };
  }
  if (search) {
    let found = [];
    try { found = find(search); } catch {}
    if (!found.length) found = find('*').filter((el) => !el.children.length && el.textContent.toLowerCase().includes(search.toLowerCase())).map((el) => el.parentElement || el);
    page.found = found.slice(0, 5).map(html);
  }
  return page;
}
