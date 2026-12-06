// node --test server/report/worker.test.js
import assert from 'node:assert/strict';
import { createVerify, generateKeyPairSync } from 'node:crypto';
import { afterEach, test } from 'node:test';

import worker, { appJwt, clean, issueFor, pkcs8FromPem, readReport } from './worker.js';

const { privateKey, publicKey } = generateKeyPairSync('rsa', { modulusLength: 2048 });
const PKCS1 = privateKey.export({ type: 'pkcs1', format: 'pem' });
const PKCS8 = privateKey.export({ type: 'pkcs8', format: 'pem' });

const realFetch = globalThis.fetch;
afterEach(() => {
  globalThis.fetch = realFetch;
});

const env = (extra = {}) => ({
  REPORT_REPO: 'someone/reports',
  GITHUB_APP_ID: '12345',
  GITHUB_APP_PRIVATE_KEY: PKCS1,
  ...extra,
});

const post = (body, headers = {}) =>
  new Request('https://example.test/report', {
    method: 'POST',
    headers: { 'CF-Connecting-IP': '203.0.113.7', ...headers },
    body: typeof body === 'string' ? body : JSON.stringify(body),
  });

const report = (extra = {}) => ({
  app: 'suisha',
  version: '0.7.0',
  os: 'macos',
  language: 'ja',
  title: 'Update · whatsapp',
  body: '$ brew upgrade --cask whatsapp\nError: something',
  note: '',
  contact: '',
  ...extra,
});

/** Stand in for GitHub; remembers what was asked. */
function fakeGitHub(calls, { failIssueOnce = false } = {}) {
  let failed = false;
  globalThis.fetch = async (url, init = {}) => {
    const path = new URL(url).pathname;
    calls.push({ path, method: init.method ?? 'GET', auth: init.headers.Authorization, body: init.body });
    const answer = (status, data) => new Response(JSON.stringify(data), { status });
    if (path === '/repos/someone/reports/installation') return answer(200, { id: 77 });
    if (path === '/app/installations/77/access_tokens') return answer(201, { token: `tok-${calls.length}` });
    if (path === '/repos/someone/reports/issues') {
      if (failIssueOnce && !failed) {
        failed = true;
        return answer(401, {});
      }
      return answer(201, { number: 42 });
    }
    return answer(404, {});
  };
}

test('cleans and cuts text', () => {
  assert.equal(clean('a\u0000b\r\nc\td\u001b[0m', 100), 'ab\nc\td[0m');
  assert.equal(clean('日本語のテキスト', 3), '日本語');
  assert.equal(clean(42, 10), '');
});

test('only Suisha reports with something in them are accepted', () => {
  assert.equal(readReport({ app: 'other', body: 'x' }), null);
  assert.equal(readReport({ app: 'suisha', body: '  ', note: '' }), null);
  assert.equal(readReport(null), null);
  const ok = readReport(report({ title: 'two\nlines', extra: 'ignored' }));
  assert.equal(ok.title, 'two lines');
  assert.equal('extra' in ok, false);
});

test('what the sender wrote cannot break out of the issue text', () => {
  const issue = issueFor(
    readReport(report({ body: 'log\n```\n# heading', note: 'hello @someone\nsecond', contact: 'me`@example.test' })),
    new Date('2026-12-05T20:10:00Z'),
  );
  assert.equal(issue.title, '[0.7.0 macos] Update · whatsapp');
  assert.match(issue.body, /````text\nlog\n```\n# heading\n````/);
  assert.match(issue.body, /> hello @\u200bsomeone\n> second/);
  assert.match(issue.body, /`me'@example.test`/);
  assert.match(issue.body, /Received: 2026-12-05 15:10 \(America\/Toronto\)/);
});

test('signs as the app with either form of the private key', async () => {
  for (const pem of [PKCS1, PKCS8]) {
    const jwt = await appJwt('12345', pem, Date.UTC(2026, 11, 5));
    const [head, claims, signature] = jwt.split('.');
    const verify = createVerify('RSA-SHA256').update(`${head}.${claims}`);
    assert.ok(verify.verify(publicKey, signature, 'base64url'));
    const payload = JSON.parse(Buffer.from(claims, 'base64url'));
    assert.equal(payload.iss, '12345');
    assert.equal(payload.exp - payload.iat, 600);
  }
  // The wrapped older form is byte for byte the newer one.
  assert.deepEqual(Buffer.from(pkcs8FromPem(PKCS1)), privateKey.export({ type: 'pkcs8', format: 'der' }));
});

test('a report becomes an issue and the number comes back', async () => {
  const calls = [];
  fakeGitHub(calls);
  const response = await worker.fetch(post(report({ note: 'It stopped half way.' })), env());
  assert.equal(response.status, 200);
  assert.deepEqual(await response.json(), { ok: true, id: 42 });
  const issue = calls.find((c) => c.path.endsWith('/issues'));
  const sent = JSON.parse(issue.body);
  assert.equal(sent.title, '[0.7.0 macos] Update · whatsapp');
  assert.match(sent.body, /It stopped half way\./);
  // The sender's address is never part of what is filed.
  assert.equal(JSON.stringify(calls).includes('203.0.113.7'), false);
});

test('a withdrawn token is replaced and the report is filed anyway', async () => {
  const calls = [];
  fakeGitHub(calls, { failIssueOnce: true });
  const response = await worker.fetch(post(report()), env({ REPORT_REPO: 'someone/reports' }));
  assert.equal(response.status, 200);
  assert.equal(calls.filter((c) => c.path.endsWith('/issues')).length, 2);
});

test('refuses what is not a report', async () => {
  const calls = [];
  fakeGitHub(calls);
  assert.equal((await worker.fetch(post('not json'), env())).status, 400);
  assert.equal((await worker.fetch(post({ app: 'x', body: 'y' }), env())).status, 400);
  assert.equal((await worker.fetch(post('x'.repeat(70000)), env())).status, 413);
  assert.equal((await worker.fetch(new Request('https://example.test/other'), env())).status, 404);
  assert.equal((await worker.fetch(new Request('https://example.test/report', { method: 'PUT' }), env())).status, 405);
  const about = await worker.fetch(new Request('https://example.test/report'), env());
  assert.match(await about.text(), /Suisha/);
  assert.equal(calls.length, 0);
});

test('rate limits answer 429 and nothing reaches GitHub', async () => {
  const calls = [];
  fakeGitHub(calls);
  const keys = [];
  const limiter = (success) => ({
    limit: async ({ key }) => {
      keys.push(key);
      return { success };
    },
  });
  const one = await worker.fetch(post(report()), env({ PER_SENDER: limiter(false), EVERYONE: limiter(true) }));
  assert.equal(one.status, 429);
  const all = await worker.fetch(post(report()), env({ PER_SENDER: limiter(true), EVERYONE: limiter(false) }));
  assert.equal(all.status, 429);
  assert.deepEqual(keys, ['203.0.113.7', '203.0.113.7', 'all']);
  assert.equal(calls.length, 0);
});

test('stops at the limit for one day', async () => {
  const calls = [];
  fakeGitHub(calls);
  const store = new Map();
  const COUNTS = {
    get: async (key) => store.get(key) ?? null,
    put: async (key, value) => void store.set(key, value),
  };
  const settings = env({ COUNTS, DAILY_LIMIT: '2' });
  assert.equal((await worker.fetch(post(report()), settings)).status, 200);
  assert.equal((await worker.fetch(post(report()), settings)).status, 200);
  assert.equal((await worker.fetch(post(report()), settings)).status, 429);
  assert.equal(calls.filter((c) => c.path.endsWith('/issues')).length, 2);
  assert.deepEqual([...store.values()], ['2']);
});

test('says so when it has not been set up', async () => {
  const response = await worker.fetch(post(report()), { REPORT_REPO: 'someone/reports' });
  assert.equal(response.status, 503);
});

test('a failure at GitHub is not passed on in detail', async () => {
  globalThis.fetch = async () => new Response('{}', { status: 500 });
  const errors = [];
  const original = console.error;
  console.error = (m) => errors.push(m);
  try {
    const response = await worker.fetch(post(report()), env({ REPORT_REPO: 'other/repo' }));
    assert.equal(response.status, 502);
    assert.deepEqual(await response.json(), { ok: false, error: 'could not file' });
    assert.equal(errors.length, 1);
  } finally {
    console.error = original;
  }
});
