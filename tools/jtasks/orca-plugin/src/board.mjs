// Loopback server for the all-projects board opened in the system browser. Static pages carry no project data;
// every project request needs the per-server token, the exact loopback Host and, when the browser sends one, the
// server's own Origin. Each card is the panel page itself, bound to one workspace by board/card.js.
import http from 'node:http';
import path from 'node:path';
import {randomBytes, timingSafeEqual} from 'node:crypto';
import {access, readFile} from 'node:fs/promises';
import {packageRoot} from './runtime.mjs';

export const boardRequests = new Set(['context','read','run.stop','run.continue','agents.list','agents.choices','agents.set']);
const themeTokens = ['background','foreground','card','card-foreground','popover','popover-foreground','secondary','secondary-foreground','muted','muted-foreground','primary','primary-foreground','accent','accent-foreground','destructive','border','input','ring','radius','font-sans','font-mono'];
const maxBody = 256 * 1024;
const kinds = {'.html':'text/html','.js':'text/javascript','.css':'text/css'};

// Only known Orca theme tokens with plain values reach the browser page.
export function cleanTheme(value) {
  if (!value || typeof value !== 'object' || Array.isArray(value)) return null;
  const theme = {};
  for (const name of themeTokens) {
    const token = value[name];
    if (typeof token === 'string' && token.trim() && token.length <= 200 && !/[;{}<>\\]/.test(token)) theme[name] = token.trim();
  }
  return Object.keys(theme).length ? theme : null;
}

async function exists(file) { try { await access(file); return true; } catch { return false; } }

// The built package keeps the shared renderer in panel/shared; the source tree keeps it in ../web.
async function sharedFile(root, name) {
  const packaged = path.join(root, 'panel', 'shared', name);
  return await exists(packaged) ? packaged : path.join(root, '..', 'web', name);
}

export async function cardPage(root = packageRoot) {
  const html = await readFile(path.join(root, 'panel', 'index.html'), 'utf8');
  const script = '<script src="bridge.js" defer></script>', style = '<link rel="stylesheet" href="panel.css">';
  if (!html.includes(script) || !html.includes(style)) throw new Error('The panel page no longer matches the board card template');
  return html.replace(style, `${style}<link rel="stylesheet" href="card.css">`).replace(script, `<script src="card.js"></script>${script}`);
}

export function startBoardServer({projects, request, theme, root = packageRoot, host = '127.0.0.1'}) {
  const token = randomBytes(24).toString('hex');
  const files = {
    '/': path.join(root, 'board', 'index.html'),
    '/board.js': path.join(root, 'board', 'board.js'),
    '/board.css': path.join(root, 'board', 'board.css'),
    '/card/card.js': path.join(root, 'board', 'card.js'),
    '/card/card.css': path.join(root, 'board', 'card.css'),
    '/card/bridge.js': path.join(root, 'panel', 'bridge.js'),
    '/card/panel.css': path.join(root, 'panel', 'panel.css'),
  };
  let port = 0;
  const headers = kind => ({
    'Content-Type': `${kind}; charset=utf-8`, 'Cache-Control': 'no-store', 'X-Content-Type-Options': 'nosniff', 'Referrer-Policy': 'no-referrer',
    'Content-Security-Policy': "default-src 'self'; script-src 'self'; style-src 'self'; img-src 'self' data:; connect-src 'self'; frame-src 'self'; frame-ancestors 'self'; base-uri 'none'; form-action 'none'",
  });
  const send = (res, status, kind, body) => { res.writeHead(status, headers(kind)); res.end(body); };
  const json = (res, status, value) => send(res, status, 'application/json', JSON.stringify(value));
  const authorized = supplied => {
    const a = Buffer.from(String(supplied || '')), b = Buffer.from(token);
    return a.length === b.length && timingSafeEqual(a, b);
  };
  async function body(req) {
    let size = 0; const chunks = [];
    for await (const chunk of req) { size += chunk.length; if (size > maxBody) throw Object.assign(new Error('Request too large'), {status:413}); chunks.push(chunk); }
    try { return JSON.parse(Buffer.concat(chunks).toString('utf8') || '{}'); } catch { throw Object.assign(new Error('Invalid JSON'), {status:400}); }
  }
  async function handle(req, res) {
    const origin = `http://${host}:${port}`;
    if (req.headers.host !== `${host}:${port}`) return json(res, 403, {error:{message:'invalid local Host',code:'forbidden'}});
    const url = new URL(req.url, origin);
    if (req.method === 'GET') {
      let file = files[url.pathname];
      if (url.pathname === '/card/index.html') return send(res, 200, 'text/html', await cardPage(root));
      if (url.pathname === '/card/shared/app.js' || url.pathname === '/card/shared/style.css') file = await sharedFile(root, path.basename(url.pathname));
      if (!file) return send(res, 404, 'text/plain', 'Not found');
      return send(res, 200, kinds[path.extname(file)], await readFile(file));
    }
    if (req.method !== 'POST' || !url.pathname.startsWith('/api/')) return send(res, 405, 'text/plain', 'Method not allowed');
    if (req.headers.origin !== undefined && req.headers.origin !== origin) return json(res, 403, {error:{message:'cross-origin requests refused',code:'forbidden'}});
    if (!authorized(req.headers['x-jtasks-token'])) return json(res, 403, {error:{message:'This board is no longer connected. Open it again from Orca.',code:'forbidden'}});
    if (!String(req.headers['content-type'] || '').startsWith('application/json')) return json(res, 415, {error:{message:'JSON required',code:'invalid_params'}});
    const input = await body(req);
    try {
      if (url.pathname === '/api/projects') return json(res, 200, {result:{projects:(await projects()).map(({id,name,run}) => ({id,name,run})), theme:await theme()}});
      if (url.pathname === '/api/request') return json(res, 200, {result:await request(input.workspace, input.name, input.input)});
      return json(res, 404, {error:{message:'Unknown request',code:'unknown_method'}});
    } catch (error) {
      return json(res, 200, {error:{message:String(error?.message || error).slice(0, 2000), code:error?.code || 'error'}});
    }
  }
  const server = http.createServer((req, res) => {
    handle(req, res).catch(error => { if (!res.headersSent) json(res, error.status || 500, {error:{message:error.status ? error.message : 'Board request failed',code:'error'}}); else res.destroy(); });
  });
  return new Promise((resolve, reject) => {
    server.once('error', reject);
    server.listen(0, host, () => {
      port = server.address().port;
      resolve({url:`http://${host}:${port}/?k=${token}`, port, close(){ server.close(); server.closeAllConnections?.(); }});
    });
  });
}
