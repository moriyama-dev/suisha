import { openUrl } from '@tauri-apps/plugin-opener';
import { api, type AppInfo } from './api';
import { i18n } from './i18n.svelte';

export const REPO_URL = 'https://github.com/moriyama-dev/suisha';

/** The app details every issue starts with. Nothing personal. */
function details(info: AppInfo | null) {
  const time = new Date().toLocaleString('sv-SE', { timeZone: 'America/Toronto' }).slice(0, 16);
  return [
    '---',
    `- Suisha: ${info?.version ?? 'unknown'}`,
    `- OS: ${info?.os ?? 'unknown'} (${navigator.userAgent.match(/\(([^)]*)\)/)?.[1] ?? ''})`,
    `- Package managers: ${info?.managers.join(', ') || 'none'}`,
    `- Language: ${i18n.lang}`,
    `- Time: ${time} (America/Toronto)`,
  ];
}

function newIssue(lines: string[], info: AppInfo | null, label: string) {
  const body = [...lines, ...details(info)].join('\n');
  openUrl(`${REPO_URL}/issues/new?labels=${label}&body=${encodeURIComponent(body)}`);
}

/** Open a new issue with the details a bug report needs. */
export function reportProblem(info: AppInfo | null) {
  newIssue(
    ['**What happened / 何が起きたか**', '', '', '**Steps to reproduce / 再現手順**', '', ''],
    info,
    'bug',
  );
}

/** Open a new issue for a feature request or an idea. */
export function sendRequest(info: AppInfo | null) {
  newIssue(
    [
      '**What would you like Suisha to do? / Suisha にしてほしいこと**',
      '',
      '',
      '**Why would it help? / それがあると何が楽になるか**',
      '',
      '',
    ],
    info,
    'enhancement',
  );
}

/** Something that went wrong: one line saying what, and the output that was on screen. */
export interface Problem {
  title: string;
  log: string[];
}

/** The end of the output, where the error is: as many of the last lines as fit. */
function tail(lines: string[], fits: (text: string) => boolean): string {
  const recent = lines.slice(-300);
  let start = recent.length;
  while (start > 0 && fits(recent.slice(start - 1).join('\n'))) start--;
  return recent.slice(start).join('\n');
}

/**
 * Open a new issue about a failed operation, with its output filled in.
 * The home folder and the user name are taken out first, and the output
 * is cut to what fits in a link.
 */
export async function reportOnGitHub(problem: Problem, info: AppInfo | null) {
  const title = await api.redactReport(problem.title);
  const output = await api.redactReport(tail(problem.log, (text) => encodeURIComponent(text).length <= 5000));
  const body = [
    '**What happened / 何が起きたか**',
    '',
    title,
    '',
    '```text',
    output.replaceAll('```', "'''"),
    '```',
    '',
    '**Anything to add? / 補足**',
    '',
    '',
    ...details(info),
  ].join('\n');
  await openUrl(
    `${REPO_URL}/issues/new?labels=bug&title=${encodeURIComponent(title)}&body=${encodeURIComponent(body)}`,
  );
}

/** The text of a report sent without a GitHub account, for the person to read before sending. */
export async function reportText(problem: Problem, info: AppInfo | null): Promise<string> {
  const output = tail(problem.log, (text) => text.length <= 12000);
  return api.redactReport([problem.title, '', output, '', ...details(info)].join('\n'));
}

export function openRepo() {
  openUrl(REPO_URL);
}
