// Receives the problem reports that people send from Suisha without a
// GitHub account, and files each one as an issue for the developer.
//
// It keeps nothing: no copy of the report, no address of the sender. The
// sender's address is only used, in memory, to stop one computer from
// sending a flood of reports.
//
// Runs on Cloudflare Workers. Settings (see README.md):
//   REPORT_REPO             owner/name of the repository that gets the issues
//   GITHUB_APP_ID           the GitHub App that files them (secret)
//   GITHUB_APP_PRIVATE_KEY  that app's private key, PEM (secret)
//   PER_SENDER, EVERYONE    rate limits (a minute at a time)
//   COUNTS, DAILY_LIMIT     a counter for the limit per day (default 200)

const LIMITS = { title: 200, body: 20000, note: 4000, contact: 200, language: 10, version: 30, os: 20 };
const MAX_REQUEST = 64 * 1024;
const GITHUB = 'https://api.github.com';
const ABOUT =
  'This address receives problem reports sent from the Suisha app.\n' +
  'https://github.com/moriyama-dev/suisha\n';

const json = (status, data) =>
  new Response(JSON.stringify(data), {
    status,
    headers: { 'Content-Type': 'application/json; charset=utf-8', 'Cache-Control': 'no-store' },
  });

/** Keep line breaks and tabs, drop other control characters, and cut to length. */
export function clean(value, max) {
  if (typeof value !== 'string') return '';
  // eslint-disable-next-line no-control-regex
  const text = value.replace(/\r\n?/g, '\n').replace(/[\u0000-\u0008\u000b-\u001f\u007f]/g, '');
  return [...text].slice(0, max).join('').trim();
}

/** The report as plain fields, or null when it is not one. */
export function readReport(data) {
  if (!data || typeof data !== 'object' || data.app !== 'suisha') return null;
  const report = {};
  for (const [key, max] of Object.entries(LIMITS)) report[key] = clean(data[key], max);
  report.title = report.title.replace(/\n/g, ' ');
  if (!report.body && !report.note) return null;
  return report;
}

/** Toronto time, which the project works in. */
function torontoTime(date) {
  return date.toLocaleString('sv-SE', { timeZone: 'America/Toronto' }).slice(0, 16);
}

/** A code fence longer than any run of backticks in the text. */
function fence(text) {
  const longest = Math.max(2, ...(text.match(/`+/g) ?? []).map((run) => run.length));
  return '`'.repeat(longest + 1);
}

const inline = (text) => (text ? '`' + text.replace(/`/g, "'") + '`' : 'unknown');

/** The issue's title and text. Everything from the sender is quoted or fenced. */
export function issueFor(report, now = new Date()) {
  const where = [report.version, report.os].filter(Boolean).join(' ');
  const title = `${where ? `[${where}] ` : ''}${report.title || 'Problem report'}`.slice(0, 250);
  const lines = ['Sent from Suisha without a GitHub account.', ''];
  if (report.note) {
    const quoted = report.note.replace(/@/g, '@\u200b').split('\n').map((l) => `> ${l}`);
    lines.push('### Note from the sender', '', ...quoted, '');
  }
  if (report.contact) lines.push('### Contact', '', inline(report.contact), '');
  if (report.body) {
    const mark = fence(report.body);
    lines.push('### Details', '', `${mark}text`, report.body, mark, '');
  }
  lines.push(
    '---',
    `- Suisha: ${inline(report.version)}`,
    `- OS: ${inline(report.os)}`,
    `- Language: ${inline(report.language)}`,
    `- Received: ${torontoTime(now)} (America/Toronto)`,
  );
  return { title, body: lines.join('\n') };
}

const base64url = (bytes) =>
  btoa(String.fromCharCode(...new Uint8Array(bytes)))
    .replace(/\+/g, '-')
    .replace(/\//g, '_')
    .replace(/=+$/, '');

/** DER length bytes. */
function derLength(n) {
  if (n < 0x80) return [n];
  const bytes = [];
  for (let rest = n; rest > 0; rest >>= 8) bytes.unshift(rest & 0xff);
  return [0x80 | bytes.length, ...bytes];
}

/**
 * The key bytes Web Crypto wants (PKCS#8). GitHub hands out the older
 * PKCS#1 form ("BEGIN RSA PRIVATE KEY"), which is wrapped here.
 */
export function pkcs8FromPem(pem) {
  const body = pem.replace(/-----[A-Z ]+-----/g, '').replace(/\s+/g, '');
  const der = Uint8Array.from(atob(body), (c) => c.charCodeAt(0));
  if (!pem.includes('BEGIN RSA PRIVATE KEY')) return der;
  // version 0, rsaEncryption, then the PKCS#1 key as an octet string.
  const head = [0x02, 0x01, 0x00, 0x30, 0x0d, 0x06, 0x09, 0x2a, 0x86, 0x48, 0x86, 0xf7, 0x0d, 0x01, 0x01, 0x01, 0x05, 0x00];
  const inner = [...head, 0x04, ...derLength(der.length), ...der];
  return Uint8Array.from([0x30, ...derLength(inner.length), ...inner]);
}

/** A short-lived token that says "this is the app". */
export async function appJwt(appId, pem, now = Date.now()) {
  const key = await crypto.subtle.importKey(
    'pkcs8',
    pkcs8FromPem(pem),
    { name: 'RSASSA-PKCS1-v1_5', hash: 'SHA-256' },
    false,
    ['sign'],
  );
  const seconds = Math.floor(now / 1000);
  const encode = (obj) => base64url(new TextEncoder().encode(JSON.stringify(obj)));
  const unsigned = `${encode({ alg: 'RS256', typ: 'JWT' })}.${encode({ iat: seconds - 60, exp: seconds + 540, iss: String(appId).trim() })}`;
  const signature = await crypto.subtle.sign('RSASSA-PKCS1-v1_5', key, new TextEncoder().encode(unsigned));
  return `${unsigned}.${base64url(signature)}`;
}

async function github(path, token, init = {}) {
  const response = await fetch(`${GITHUB}${path}`, {
    ...init,
    headers: {
      Accept: 'application/vnd.github+json',
      Authorization: `Bearer ${token}`,
      'User-Agent': 'suisha-report',
      'X-GitHub-Api-Version': '2022-11-28',
      ...(init.body ? { 'Content-Type': 'application/json' } : {}),
    },
  });
  if (!response.ok) throw new Error(`GitHub ${path.split('/').slice(-1)[0]}: ${response.status}`);
  return response.json();
}

// The token for the repository lasts an hour; one is reused while it is fresh.
let cached = { token: '', until: 0 };

async function repoToken(env) {
  if (cached.token && Date.now() < cached.until) return cached.token;
  const jwt = await appJwt(env.GITHUB_APP_ID, env.GITHUB_APP_PRIVATE_KEY);
  const installation = await github(`/repos/${env.REPORT_REPO}/installation`, jwt);
  const access = await github(`/app/installations/${installation.id}/access_tokens`, jwt, {
    method: 'POST',
    body: JSON.stringify({ repositories: [env.REPORT_REPO.split('/')[1]], permissions: { issues: 'write' } }),
  });
  cached = { token: access.token, until: Date.now() + 50 * 60 * 1000 };
  return cached.token;
}

async function fileIssue(env, report) {
  const issue = issueFor(report);
  const send = async () =>
    github(`/repos/${env.REPORT_REPO}/issues`, await repoToken(env), {
      method: 'POST',
      body: JSON.stringify(issue),
    });
  try {
    return (await send()).number;
  } catch {
    // The remembered token may have been withdrawn: once more with a new one.
    cached = { token: '', until: 0 };
    return (await send()).number;
  }
}

async function allowed(limiter, key) {
  if (!limiter) return true;
  return (await limiter.limit({ key })).success;
}

/** A ceiling on the reports filed in one day (UTC), whoever sends them. */
async function underDailyLimit(env, now = new Date()) {
  if (!env.COUNTS) return true;
  const key = `day:${now.toISOString().slice(0, 10)}`;
  const count = Number(await env.COUNTS.get(key)) || 0;
  if (count >= (Number(env.DAILY_LIMIT) || 200)) return false;
  await env.COUNTS.put(key, String(count + 1), { expirationTtl: 3 * 86400 });
  return true;
}

export default {
  async fetch(request, env) {
    const { pathname } = new URL(request.url);
    if (pathname !== '/report') return new Response('Not found\n', { status: 404 });
    if (request.method === 'GET' || request.method === 'HEAD') return new Response(ABOUT);
    if (request.method !== 'POST') return new Response('Method not allowed\n', { status: 405 });

    const sender = request.headers.get('CF-Connecting-IP') ?? 'unknown';
    if (!(await allowed(env.PER_SENDER, sender))) return json(429, { ok: false, error: 'too many' });

    const text = await request.text();
    if (text.length > MAX_REQUEST) return json(413, { ok: false, error: 'too large' });
    let data;
    try {
      data = JSON.parse(text);
    } catch {
      return json(400, { ok: false, error: 'not json' });
    }
    const report = readReport(data);
    if (!report) return json(400, { ok: false, error: 'not a report' });

    if (!(await allowed(env.EVERYONE, 'all'))) return json(429, { ok: false, error: 'too many' });
    if (!env.REPORT_REPO || !env.GITHUB_APP_ID || !env.GITHUB_APP_PRIVATE_KEY) {
      return json(503, { ok: false, error: 'not set up' });
    }
    if (!(await underDailyLimit(env))) return json(429, { ok: false, error: 'too many' });
    try {
      return json(200, { ok: true, id: await fileIssue(env, report) });
    } catch (e) {
      // The reason goes to the Worker's log; the sender only learns that it failed.
      console.error(String(e));
      return json(502, { ok: false, error: 'could not file' });
    }
  },
};
