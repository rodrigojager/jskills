'use strict';
// Loaded before bridge.js in a board card: gives the unchanged panel page the window.orca.plugin surface it expects,
// bound to one workspace. Requests go through the board page, which holds the token.
(() => {
  const workspace = new URLSearchParams(location.search).get('ws');
  const board = window.parent !== window ? window.parent.jtasksBoard : null;
  const listeners = {};
  document.documentElement.dataset.host = 'board';
  window.orca = {plugin:{
    async request(name, input, options = {}) {
      if (name.startsWith('updates.')) return {state:'disabled', message:'Updates are managed from the Orca panel.'};
      if (!board || !workspace) throw new Error('Open this card from the jtasks board.');
      return board.request(workspace, name, input, options.timeoutMs);
    },
    on(name, handler) { listeners[name] = handler; return {dispose(){ delete listeners[name]; }}; },
  }};
  window.jtasksCard = {emit(name, payload) { listeners[name]?.(payload); }};
})();
