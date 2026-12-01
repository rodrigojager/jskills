'use strict';
// All running projects: one card per workspace with a live controller. Each card is the Orca panel page in a
// same-origin frame; this page owns the token and forwards the card's requests to the plugin worker.
(() => {
  const params = new URLSearchParams(location.search);
  let token = params.get('k');
  if (token) { sessionStorage.setItem('jtasks-board', token); history.replaceState(null, '', location.pathname); }
  else token = sessionStorage.getItem('jtasks-board') || '';
  const grid = document.querySelector('#grid'), status = document.querySelector('#status'), count = document.querySelector('#count');
  const alert = document.querySelector('#alert'), empty = document.querySelector('#empty');
  const cards = new Map();
  // Until the sidebar has shared Orca's theme, cards use the jtasks dark palette of the standalone dashboard.
  const fallbackTheme = {background:'#101214', foreground:'#e6e9ee', card:'#191c20', secondary:'#22262b', 'secondary-foreground':'#e6e9ee', muted:'#22262b', 'muted-foreground':'#9ba4af', primary:'#a8e9ca', 'primary-foreground':'#13281f', accent:'#2d343a', 'accent-foreground':'#ffffff', destructive:'#f39393', border:'#30353b', input:'#131619', radius:'10px'};
  let theme = null, syncing = false, loaded = false;

  async function api(route, body, timeoutMs = 30000) {
    let response;
    try {
      response = await fetch(route, {method:'POST', cache:'no-store', headers:{'Content-Type':'application/json','X-Jtasks-Token':token}, body:JSON.stringify(body || {}), signal:AbortSignal.timeout(timeoutMs)});
    } catch (error) {
      throw Object.assign(new Error(error?.name === 'TimeoutError' ? 'The request timed out.' : 'Orca is not answering. Open this board again from Orca.'), {code: error?.name === 'TimeoutError' ? 'timeout' : 'disconnected'});
    }
    let data;
    try { data = await response.json(); } catch { throw Object.assign(new Error('Orca is not answering. Open this board again from Orca.'), {code:'disconnected'}); }
    if (data.error) throw Object.assign(new Error(data.error.message), {code:data.error.code});
    return data.result;
  }
  window.jtasksBoard = {request:(workspace, name, input, timeoutMs) => api('/api/request', {workspace, name, input}, timeoutMs || 30000)};

  function applyTheme(doc) {
    if (!theme || !doc?.documentElement) return;
    for (const [name, value] of Object.entries(theme)) doc.documentElement.style.setProperty(`--orca-${name}`, value);
  }
  function addCard(project, before) {
    const card = document.createElement('article'), frame = document.createElement('iframe');
    card.className = 'board-card';
    frame.title = `jtasks · ${project.name}`;
    frame.src = `/card/index.html?ws=${encodeURIComponent(project.id)}`;
    frame.addEventListener('load', () => applyTheme(frame.contentDocument));
    card.append(frame);
    grid.insertBefore(card, before);
    cards.set(project.id, {card, frame, run:project.run});
  }
  // Frames are never moved: moving an iframe reloads it and loses its open tab and scroll.
  function render(projects) {
    if (!loaded) { grid.replaceChildren(); loaded = true; grid.removeAttribute('aria-busy'); }
    const ids = new Set(projects.map(p => p.id));
    for (const [id, entry] of cards) if (!ids.has(id)) { entry.card.remove(); cards.delete(id); }
    projects.forEach((project, index) => {
      const entry = cards.get(project.id);
      if (!entry) {
        const next = projects.slice(index + 1).map(p => cards.get(p.id)?.card).find(Boolean) || null;
        addCard(project, next);
      } else if (entry.run !== project.run) {
        entry.run = project.run;
        entry.frame.contentWindow?.jtasksCard?.emit('context.changed', {});
      }
    });
    empty.hidden = projects.length > 0;
    grid.hidden = projects.length === 0;
    count.hidden = projects.length === 0;
    count.textContent = `${projects.length} running`;
  }
  async function sync() {
    if (syncing) return;
    syncing = true;
    try {
      const data = await api('/api/projects', {}, 60000);
      const next = data.theme || fallbackTheme;
      if (JSON.stringify(next) !== JSON.stringify(theme)) {
        theme = next; applyTheme(document);
        for (const entry of cards.values()) applyTheme(entry.frame.contentDocument);
      }
      render(data.projects);
      alert.hidden = true;
      status.textContent = `Updated ${new Date().toLocaleTimeString([], {hour:'2-digit', minute:'2-digit', second:'2-digit'})}`;
    } catch (error) {
      alert.hidden = false;
      alert.textContent = error.code === 'disconnected' || error.code === 'forbidden'
        ? 'This board is no longer connected to Orca. Open it again with “jtasks: Open all running projects”.'
        : `Could not list running projects: ${error.message}`;
      status.textContent = 'Not updated';
      if (!loaded) { grid.replaceChildren(); grid.removeAttribute('aria-busy'); }
    } finally { syncing = false; }
  }
  document.querySelector('#refresh').onclick = sync;
  document.addEventListener('visibilitychange', () => { if (!document.hidden) sync(); });
  setInterval(() => { if (!document.hidden) sync(); }, 15000);
  sync();
})();
