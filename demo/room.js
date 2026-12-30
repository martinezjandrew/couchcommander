/* Draws the pretend room from a plain state object. Whoever owns the state
   (the page itself, or the mock server) passes it to Room.render(). */
window.Room = (() => {
  const $ = (s) => document.querySelector(s);
  function mount(el, act) {
    el.innerHTML = `
      <div class="screen" data-show="pc" role="img" aria-label="Projector screen">
        <div class="scene pc"><div class="win"><b></b><span></span></div><div class="bar"></div>
          <svg class="cursor" viewBox="0 0 12 18"><path d="M1 1v14l3.4-3.2L6.6 17l2.3-1-2.2-5H11z" fill="#fff" stroke="#000"/></svg></div>
        <div class="scene film"><i></i></div>
        <div class="scene none"><span></span></div>
        <div class="scene off"><span>The switch is off</span></div>
        <div class="osd"></div>
      </div>
      <p class="said" aria-live="polite"></p>
      <div class="switch">
        <button data-act="panel">Switch</button>
        <div class="leds">${[1, 2, 3, 4, 5].map((n) => `<span data-n="${n}"><i></i>${n}</span>`).join('')}</div>
        <div class="flags"></div>
      </div>
      <div class="toggles">
        <button data-act="pc">Mini PC<small></small></button>
        <button data-act="uhd">UHD player<small></small></button>
        <button data-act="xiao">XIAO<small></small></button>
      </div>`;
    el.addEventListener('click', (e) => {
      const b = e.target.closest('[data-act]');
      if (b) act(b.dataset.act);
    });
  }
  function render(s) {
    const src = { 1: 'pc', 2: 'uhd' }[s.input];
    const live = src && s[src];
    $('.screen').dataset.show = !s.power ? 'off' : !live ? 'none' : src === 'pc' ? 'pc' : 'film';
    $('.none span').textContent = src
      ? `${src === 'pc' ? 'Mini PC' : 'UHD player'} is off` : `HDMI ${s.input}: nothing plugged in`;
    $('.osd').textContent = `HDMI ${s.input}`;
    $('.osd').hidden = !s.power;
    // With a real desktop behind HDMI 1, show it in place of the drawn one.
    if (s.desktop && !$('.pc iframe')) {
      $('.pc').innerHTML += `<iframe title="Mini PC desktop" src="http://${location.hostname}:6080/desktop.html"></iframe>`;
      $('.osd').classList.add('low');
    }
    $('.pc .win b').textContent = s.title;
    $('.pc .win span').textContent = s.text;
    $('.cursor').style.left = s.x + '%';
    $('.cursor').style.top = s.y + '%';
    document.querySelectorAll('.leds span').forEach((l) =>
      l.classList.toggle('on', s.power && +l.dataset.n === s.input));
    $('.flags').innerHTML = `Auto ${s.auto ? 'on' : 'off'}<br>ARC ${s.arc ? 'on' : 'off'}`;
    for (const [k, yes, no] of [['pc', 'on', 'off'], ['uhd', 'on', 'off'], ['xiao', 'online', 'unplugged']]) {
      const b = $(`[data-act=${k}]`);
      b.setAttribute('aria-pressed', !!s[k]);
      b.querySelector('small').textContent = s[k] ? yes : no;
    }
    $('.said').textContent = s.said;
    $('.said').classList.toggle('bad', !!s.bad);
  }
  return { mount, render };
})();
