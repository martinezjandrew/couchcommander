/* TV keys: arrows move a highlight between the things you can press, Enter
   (OK) presses the highlighted one, Escape goes back.

   While a video fills the screen: OK plays and pauses, left and right skip,
   up or down brings up the player's own buttons, and Back leaves. When the
   site offers to skip an intro, say, OK does that instead.

   What a service needs on top of this is in skins.js. */
(() => {
  const PRESSABLE = 'a[href],button,input:not([type=hidden]),select,textarea,summary,iframe,video[controls],' +
    '[role=button],[role=link],[role=menuitem],[role=menuitemradio],[role=tab],[role=option],[role=checkbox],' +
    '[role=radio],[role=switch],[role=slider],[contenteditable=true],[tabindex]:not([tabindex="-1"])';
  const DIR = { ArrowLeft: [-1, 0], ArrowRight: [1, 0], ArrowUp: [0, -1], ArrowDown: [0, 1] };
  const PLAYER_BUTTONS_FOR = 6000;   // ms without a key before they go away
  let target = null, before = null, lastBox = null, ring = null, controls = 0, left = false;

  const noPointer = document.createElement('style');
  noPointer.textContent = '*{cursor:none!important}';

  /* The hub page has its own arrow keys. */
  const off = () => document.documentElement?.dataset.tvKeys === 'own';

  // ── finding things to press ─────────────────────────────────────────
  function* everything(root) {
    for (const el of root.querySelectorAll('*')) {
      yield el;
      const shadow = el.openOrClosedShadowRoot || el.shadowRoot;
      if (shadow) yield* everything(shadow);
    }
  }
  const up = (el) => el.assignedSlot || el.parentElement || el.getRootNode().host || null;
  function within(el, box) { for (; el; el = up(el)) if (el === box) return true; return false; }
  function at(x, y) {
    let el = document.elementFromPoint(x, y), inner;
    while (el && (inner = (el.openOrClosedShadowRoot || el.shadowRoot)?.elementFromPoint(x, y)) && inner !== el) el = inner;
    return el;
  }
  function scroller(el) {
    for (el = up(el); el && el !== document.body && el !== document.documentElement; el = up(el))
      if (/auto|scroll/.test(getComputedStyle(el).overflow)) return el;
    return null;
  }
  const onScreen = (r) => r.right > 4 && r.bottom > 4 && r.left < innerWidth - 4 && r.top < innerHeight - 4;

  function usable(el, reach) {
    if (el === ring || el.disabled || el.closest('[aria-hidden=true],[inert]') || el === card) return null;
    const r = el.getBoundingClientRect();
    if (r.width < 8 || r.height < 8) return null;
    if (el.tagName === 'IFRAME' && (r.width < 100 || r.height < 40)) return null;
    if (r.bottom < -innerHeight * reach || r.top > innerHeight * (1 + reach)) return null;
    if (r.right < -innerWidth * reach || r.left > innerWidth * (1 + reach)) return null;
    if (el.checkVisibility && !el.checkVisibility({ visibilityProperty: true, opacityProperty: true })) return null;
    if (onScreen(r)) {                    // covered by something else?
      const cx = (Math.max(r.left, 0) + Math.min(r.right, innerWidth)) / 2;
      const cy = (Math.max(r.top, 0) + Math.min(r.bottom, innerHeight)) / 2;
      const seen = [[cx, cy], [r.left + 6, r.top + 6], [r.right - 6, r.bottom - 6]].some(([x, y]) => {
        const hit = at(x, y);
        return hit && (within(hit, el) || within(el, hit));
      });
      if (!seen) {                        // fine if it only needs scrolling to
        const s = scroller(el)?.getBoundingClientRect();
        if (!s || (cx > s.left && cx < s.right && cy > s.top && cy < s.bottom)) return null;
      }
    }
    return r;
  }

  function candidates(reach) {
    let modal = null;
    const found = [];
    for (const el of everything(document)) {
      if (el.matches('dialog[open],[aria-modal=true]') && el.getClientRects().length && el.checkVisibility()) modal = el;
      if (el.matches(PRESSABLE)) found.push(el);
    }
    const list = [];
    for (const el of found) {
      if (modal && !within(el, modal)) continue;
      const box = usable(el, reach);
      if (box) list.push({ el, box });
    }
    // A card is often a pressable thing wrapped in another: keep the outer
    // one when they cover the same spot, or the card would take two presses.
    return list.filter(({ el, box }) => !list.some((o) => o.el !== el && within(el, o.el) &&
      o.box.width * o.box.height < box.width * box.height * 1.6));
  }

  // ── the highlight ───────────────────────────────────────────────────
  function drawRing() {
    if (!target) return;
    if (!target.isConnected || !target.getClientRects().length) {
      // A pop-up closed: go back to what was highlighted before it.
      const was = before;
      hideRing();
      if (was && usable(was, .5)) select(was);
      return;
    }
    if (!ring) {
      ring = document.createElement('div');
      ring.style.cssText = 'all:initial;position:fixed;inset:auto;margin:0;padding:0;background:none;pointer-events:none;' +
        'box-sizing:border-box;border:max(4px,.32vw) solid #fff;border-radius:max(8px,.7vw);' +
        'box-shadow:0 0 0 max(3px,.22vw) #000,inset 0 0 0 1px #000;z-index:2147483647;overflow:visible';
      if ('popover' in ring) ring.popover = 'manual';
    }
    if (!ring.isConnected) document.documentElement.append(ring);
    try { if (ring.popover && !ring.matches(':popover-open')) ring.showPopover(); } catch {}
    const r = target.getBoundingClientRect(), pad = 6;
    lastBox = r;
    // Kept on the screen even when the thing itself runs past the edge.
    const l = Math.max(3, r.left - pad), t = Math.max(3, r.top - pad);
    ring.style.left = l + 'px';
    ring.style.top = t + 'px';
    ring.style.width = Math.min(innerWidth - 3, r.right + pad) - l + 'px';
    ring.style.height = Math.min(innerHeight - 3, r.bottom + pad) - t + 'px';
    ring.style.display = onScreen(r) ? 'block' : 'none';
    requestAnimationFrame(drawRing);
  }
  const inPopup = (el) => { for (; el; el = up(el)) if (el.matches('dialog,[aria-modal=true],[role=dialog]')) return true; return false; };
  function hideRing() { target = before = null; ring?.remove(); }
  document.addEventListener('fullscreenchange', () => { try { ring?.hidePopover?.(); } catch {} });

  function pretendHover(el, types = ['pointerover', 'pointerenter', 'mouseover', 'mouseenter', 'pointermove', 'mousemove']) {
    const r = el.getBoundingClientRect();
    for (const t of types) {
      const E = t.startsWith('pointer') ? PointerEvent : MouseEvent;
      el.dispatchEvent(new E(t, { bubbles: !t.endsWith('enter') && !t.endsWith('leave'), composed: true, view: window,
        clientX: r.left + r.width / 2, clientY: r.top + r.height / 2 }));
    }
  }

  function select(el) {
    const fresh = !target;
    if (target && target !== el && target.isConnected)
      pretendHover(target, ['pointerout', 'pointerleave', 'mouseout', 'mouseleave']);
    if (target && inPopup(el) && !inPopup(target)) before = target;
    else if (!inPopup(el)) before = null;
    target = el;
    if (!el.matches('a[href],button,input,select,textarea,summary,iframe,[tabindex],[contenteditable=true]')) el.tabIndex = -1;
    // Text boxes wait for OK, so the arrows keep moving past them.
    if (isText(el) || el.tagName === 'SELECT') document.activeElement?.blur?.(); else el.focus({ preventScroll: true });
    const r = el.getBoundingClientRect();
    if (r.top < innerHeight * .1 || r.bottom > innerHeight * .88 || r.left < 0 || r.right > innerWidth)
      el.scrollIntoView({ block: 'center', inline: 'nearest', behavior: 'smooth' });
    pretendHover(el);
    if (fresh) requestAnimationFrame(drawRing);
  }

  // ── moving ──────────────────────────────────────────────────────────
  const gap = (a1, a2, b1, b2) => Math.max(0, b1 - a2, a1 - b2);
  function nearest(from, [dx, dy], list) {
    let best = null, score = Infinity;
    for (const { el, box } of list) {
      if (el === target) continue;
      const mx = (box.left + box.right - from.left - from.right) / 2;
      const my = (box.top + box.bottom - from.top - from.bottom) / 2;
      const along = dx ? mx * dx : my * dy;
      if (along < 4) continue;
      const ahead = dx ? (dx > 0 ? box.left - from.right : from.left - box.right)
                       : (dy > 0 ? box.top - from.bottom : from.top - box.bottom);
      // Must really be in that direction, not just overlapping.
      if (ahead < -Math.min(dx ? from.width : from.height, dx ? box.width : box.height) * .6) continue;
      const side = dx ? gap(from.top, from.bottom, box.top, box.bottom) : gap(from.left, from.right, box.left, box.right);
      if (dx && side > from.height * .5) continue;      // left and right stay in the row
      const s = Math.max(0, ahead) + side * 2.5 + (dx ? Math.abs(my) : Math.abs(box.left - from.left)) * .25;
      if (s < score) { score = s; best = el; }
    }
    return best;
  }
  function closest(x, y, list) {
    let best = null, score = Infinity;
    for (const { el, box } of list) {
      const s = Math.hypot(gap(x, x, box.left, box.right), gap(y, y, box.top, box.bottom));
      if (onScreen(box) && s < score) { score = s; best = el; }
    }
    return best;
  }

  function move(d, retried) {
    if (target && !(target.isConnected && usable(target, .5))) hideRing();
    if (!target) {
      const start = !lastBox && firstPick();
      if (start) return select(start);
      // Start near where the highlight last was, or left of the middle.
      const [x, y] = lastBox ? [lastBox.left + 10, lastBox.top + 10] : [innerWidth * .25, innerHeight * .45];
      const first = closest(x, y, candidates(0));
      if (first) return select(first);
    }
    const from = target ? target.getBoundingClientRect() : { left: 0, right: innerWidth, top: innerHeight / 2, bottom: innerHeight / 2, width: innerWidth, height: 0 };
    const next = nearest(from, d, candidates(d[1] ? .7 : .4));
    if (next) return select(next);
    if (window !== top) return parent.postMessage({ tvKeysLeave: d }, '*');
    if (d[1] && !retried) {               // nothing that way: scroll, look again
      const before = scrollY;
      scrollBy({ top: d[1] * innerHeight * .6, behavior: 'instant' });
      if (scrollY !== before) setTimeout(() => move(d, true), 120);
    }
  }
  /* An embedded frame ran out of things in that direction. */
  addEventListener('message', (e) => {
    const d = e.data?.tvKeysLeave;
    if (!Array.isArray(d) || off()) return;
    const frame = [...document.querySelectorAll('iframe')].find((f) => f.contentWindow === e.source);
    if (!frame) return;
    window.focus();
    if (!target) { target = frame; requestAnimationFrame(drawRing); } else target = frame;
    move([Math.sign(d[0]), Math.sign(d[1])]);
  });

  // ── video ───────────────────────────────────────────────────────────
  function player() {
    let best = null, area = 0;
    for (const el of everything(document)) {
      if (el.tagName !== 'VIDEO') continue;
      const r = el.getBoundingClientRect(), a = r.width * r.height;
      if (a > area) { area = a; best = el; }
    }
    return { video: best, fills: area > innerWidth * innerHeight * .8 };
  }
  function watching() {
    const { video, fills } = player();
    if (!video || !video.readyState) return null;
    if (document.fullscreenElement) return video;
    // A trailer playing behind a home page also fills the screen, but has
    // plenty to press on top of it. A player has a handful.
    return fills && candidates(0).length <= 14 ? video : null;
  }
  const wake = (video) => pretendHover(at(innerWidth / 2, innerHeight / 2) || video, ['pointermove', 'mousemove']);

  function skip(video, dir) {
    const before = video.currentTime;
    if (/(^|\.)netflix\.com$/.test(location.hostname)) return;     // breaks if anything else moves it
    setTimeout(() => {                    // the site ignored the arrow key
      if (Math.abs(video.currentTime - before) < 2) video.currentTime = Math.max(0, before + dir * 10);
    }, 350);
  }
  function bigPicture() {
    if (document.fullscreenElement) return document.exitFullscreen();
    const { video } = player();
    if (!video) return;
    const button = [...everything(document)].find((el) => el.matches(
      '.ytp-fullscreen-button,button[aria-label*="full screen" i],button[aria-label*="fullscreen" i],button[data-uia*="fullscreen" i],button[title*="full screen" i],button[title*="fullscreen" i]'));
    if (button) button.click();
    setTimeout(() => { if (!document.fullscreenElement) video.requestFullscreen().catch(() => {}); }, 250);
  }

  // ── keys ────────────────────────────────────────────────────────────
  const isText = (el) => !!el && (el.isContentEditable || el.tagName === 'TEXTAREA' ||
    (el.tagName === 'INPUT' && !/^(button|submit|reset|checkbox|radio|range|image|file|color)$/.test(el.type)));
  function focused() {
    let el = document.activeElement;
    for (let s; el && (s = (el.openOrClosedShadowRoot || el.shadowRoot)?.activeElement);) el = s;
    return el;
  }

  function goBack() {
    const start = location.href;
    history.back();
    setTimeout(() => {
      if (!left && location.href === start && document.visibilityState === 'visible') browser.runtime.sendMessage('close');
    }, 900);
  }
  addEventListener('pagehide', () => { left = true; });
  addEventListener('pageshow', () => { left = false; });

  function press(el) {
    if (isText(el)) return el.focus();
    if (el.tagName === 'SELECT') { el.focus(); try { el.showPicker(); } catch {} return; }
    if (el.tagName === 'IFRAME') return el.contentWindow.focus();
    pretendHover(el, ['pointerdown', 'mousedown', 'pointerup', 'mouseup']);
    el.click();
  }

  addEventListener('keydown', (e) => {
    if (!e.isTrusted || off() || e.altKey || e.ctrlKey || e.metaKey) return;
    const d = DIR[e.key];
    const el = focused();
    if (!noPointer.isConnected) document.documentElement.append(noPointer);
    const take = () => { e.preventDefault(); e.stopImmediatePropagation(); };

    // The remote's full screen button. Firefox only lets a page go full screen
    // after a key like Enter, so F11 alone would be ignored.
    if (e.key === 'Enter' && e.shiftKey && !isText(el)) { take(); return bigPicture(); }
    if (!d && e.key !== 'Enter' && e.key !== 'Escape') return;

    if (isText(el)) {                     // typing
      const menu = el.getAttribute('aria-expanded') === 'true';
      if (e.key === 'Escape') { take(); el.blur(); if (el !== target) select(el); return; }
      if (d && d[1] && !menu && el.tagName === 'INPUT') {
        take(); el.blur(); if (target !== el) { target ? target = el : select(el); } return move(d);
      }
      return;
    }
    if (el?.tagName === 'SELECT' && e.key !== 'Escape' && el.matches(':open')) return;

    const video = watching();
    if (video) {
      const showing = Date.now() - controls < PLAYER_BUTTONS_FOR;
      if (!showing && target) hideRing();
      if (e.key === 'Escape') {
        take();
        if (showing && target) { controls = 0; return hideRing(); }
        if (document.fullscreenElement) return document.exitFullscreen();
        return goBack();
      }
      wake(video);
      if (showing) { controls = Date.now(); take(); return d ? move(d) : target ? press(target) : undefined; }
      if (e.key === 'Enter' && offered?.isConnected && usable(offered, 0)) { take(); return press(offered); }
      if (e.key === 'Enter') { take(); return video.paused ? video.play() : video.pause(); }
      if (d[1]) { take(); controls = Date.now(); lastBox = null; return void setTimeout(() => {
        const pick = closest(innerWidth / 2, innerHeight * .92, candidates(0));
        if (pick) select(pick);
      }, 150); }
      el?.blur?.();
      return skip(video, d[0]);           // the site sees the key as well
    }

    if (d) {
      if (el?.matches?.('input[type=range],[role=slider]') && d[0]) return;
      take(); return move(d);
    }
    if (e.key === 'Enter') {
      const it = target?.isConnected ? target : null;
      if (it) { take(); press(it); }
      return;
    }
    // Back: let an open dialog or menu close itself first.
    const open = () => [...everything(document)].find((x) =>
      x.matches('dialog[open],[aria-modal=true],[role=dialog],[role=menu]') && x.checkVisibility({ visibilityProperty: true, opacityProperty: true }) && onScreen(x.getBoundingClientRect()));
    const was = open();
    if (!was) { take(); return goBack(); }
    setTimeout(() => { if (open() === was) goBack(); }, 400);
  }, true);

  // ── talking to the hub, through the add-on's background page ─────────
  const tell = (m) => browser.runtime.sendMessage(m).catch(() => {});
  const real = (e) => e.composedPath()[0];
  addEventListener('focusin', (e) => {
    const el = real(e);
    if (!isText(el) || el.readOnly) return;
    const password = el.type === 'password';
    tell({ type: 'editing', box: { password, value: password ? '' : (el.value ?? el.textContent).slice(0, 2000),
      label: (el.getAttribute('aria-label') || el.placeholder || el.labels?.[0]?.textContent || '').trim().slice(0, 60) } });
  }, true);
  addEventListener('focusout', (e) => { if (isText(real(e))) tell({ type: 'editing', box: null }); }, true);

  function fill(text) {
    const el = focused();
    if (!isText(el)) return;
    if (el.isContentEditable) {
      getSelection().selectAllChildren(el);
      document.execCommand('insertText', false, text);
      return;
    }
    // Sites built on React only notice a change made the way the browser does it.
    const proto = el.tagName === 'TEXTAREA' ? HTMLTextAreaElement : HTMLInputElement;
    Object.getOwnPropertyDescriptor(proto.prototype, 'value').set.call(el, text);
    el.dispatchEvent(new InputEvent('input', { bubbles: true, composed: true, inputType: 'insertText', data: text }));
    el.dispatchEvent(new Event('change', { bubbles: true }));
  }

  // ── skins ───────────────────────────────────────────────────────────
  const skin = skinFor(location.hostname, location.pathname);
  if (skin) {
    const style = document.createElement('style');
    // One rule each, because a browser drops a whole list over one bad entry
    style.textContent = (skin.hide || []).map((s) => `${s}{display:none!important}`).join('\n') + (skin.css || '');
    const put = () => (document.head || document.documentElement).append(style);
    document.documentElement ? put() : addEventListener('DOMContentLoaded', put);
  }
  const find = (selector) => {
    try {
      return skin?.shadow ? [...everything(document)].filter((el) => el.matches(selector)) : [...document.querySelectorAll(selector)];
    } catch { return []; }
  };
  function firstPick() {
    for (const s of skin?.start || []) {
      const el = find(s).map((x) => (x.matches(PRESSABLE) ? x : x.querySelector(PRESSABLE) || x))
        .find((x) => { const r = usable(x, 0); return r && onScreen(r); });
      if (el) return el;
    }
    return null;
  }
  const words = (el) => (el.getAttribute('aria-label') || el.textContent || '').replace(/\s+/g, ' ').trim();

  /* Buttons worth having on the phone right now: skipping, the next episode,
     or whose profile to open. */
  let quick = new Map(), told = '[]', offered = null;
  function lookForQuick() {
    const found = new Map(), add = (name, el) => {
      if (el && !found.has(name) && found.size < 6 && usable(el, 0) && onScreen(el.getBoundingClientRect())) found.set(name, el);
    };
    for (const [name, selectors] of Object.entries(skin?.quick || {})) for (const s of selectors) for (const el of find(s)) add(name, el);
    if (document.querySelector('video') || skin?.shadow) {
      const { video } = player(), r = video?.getBoundingClientRect();
      if (r && r.width * r.height > innerWidth * innerHeight * .3)
        for (const el of find('button,[role=button],a')) {
          const text = words(el);
          if (text && text.length < 40) for (const [name, says] of QUICK_WORDS) if (says.test(text)) { add(name, el); break; }
        }
    }
    const asks = !found.size && find('h1,h2,h3,[role=heading]').some((h) => WHO.test(words(h)) && h.checkVisibility());
    if (asks) for (const { el } of candidates(0)) {
      const name = words(el) || el.querySelector('img')?.alt || '';
      if (name && name.length <= 25 && !NOT_A_PROFILE.test(name)) add(`Watch as ${name}`, el);
    }
    return found;
  }
  function refreshQuick() {
    if (document.visibilityState !== 'visible' || off()) return;
    quick = lookForQuick();
    const now = JSON.stringify([...quick.keys()]);
    if (now !== told) { told = now; tell({ type: 'quick', names: [...quick.keys()] }); }
    // Offer it to the OK button too, the way TV apps do. Not for music controls.
    const offer = [...quick].find(([name]) => /^(Skip|Next episode|Keep|Start)/.test(name))?.[1] || null;
    if (offer !== offered) {
      offered = offer;
      if (offer && watching()) { controls = Date.now(); select(offer); }
    }
    // TV apps always have something highlighted
    if (skin && window === top && !target && !lastBox && !watching() && !isText(focused()) && document.readyState === 'complete') {
      const start = firstPick();
      if (start) select(start);
    }
  }
  setInterval(refreshQuick, 1000);

  let card = null;
  function showCode(code) {
    card?.remove(); card = null;
    if (!code || window !== top) return;
    card = document.createElement('div');
    card.style.cssText = 'all:initial;position:fixed;inset:auto;right:4vw;top:4vw;margin:0;padding:2vw 3vw;border:0;' +
      'border-radius:1.2vw;background:#f6f1ea;color:#000;z-index:2147483647;text-align:center;font:500 1.7vw/1.3 system-ui,sans-serif';
    const digits = document.createElement('div');
    digits.style.cssText = 'font:700 6.5vw/1.15 system-ui,sans-serif;letter-spacing:.12em;margin-right:-.12em';
    digits.textContent = code;
    card.append('Type this on your phone', digits);
    if ('popover' in card) card.popover = 'manual';
    (document.fullscreenElement || document.documentElement).append(card);
    try { card.showPopover(); } catch {}
  }

  browser.runtime.onMessage.addListener((m) => {
    if (m.type === 'text') fill(m.text);
    if (m.type === 'quick') { const el = quick.get(m.name); if (el?.isConnected) press(el); }
    if (m.type === 'code') showCode(m.code);
    if (m.type === 'play') {
      const media = player().video || document.querySelector('audio');
      if (!media || !media.readyState) return Promise.resolve(false);
      media.paused ? media.play() : media.pause();
      return Promise.resolve(true);
    }
  });
  if (window === top) {
    const ask = () => browser.runtime.sendMessage('code?').then((c) => c && showCode(c)).catch(() => {});
    document.readyState === 'loading' ? addEventListener('DOMContentLoaded', ask) : ask();
  }

  /* Someone picked up the mouse: get out of the way. */
  addEventListener('mousemove', (e) => { if (e.isTrusted && (e.movementX || e.movementY)) { noPointer.remove(); hideRing(); } }, true);
})();
