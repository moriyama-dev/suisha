<script lang="ts">
  import { api } from '$lib/api';
  import { reportOnGitHub, reportText, type Problem } from '$lib/feedback';
  import { i18n, t, tMessage } from '$lib/i18n.svelte';
  import { app } from '$lib/state.svelte';

  // Two ways to tell the developer about a failure: a GitHub issue for
  // people with an account, and a direct report for everyone else.
  let { problem }: { problem: () => Problem } = $props();

  let dialog = $state<HTMLDialogElement | undefined>();
  let title = $state('');
  let body = $state('');
  let note = $state('');
  let contact = $state('');
  let sending = $state(false);
  let sentId = $state<string | null>(null);
  let error = $state('');
  // The form is only built once someone asks for it: the history shows
  // these buttons on every failed entry.
  let opened = $state(false);

  async function open() {
    const p = problem();
    title = await api.redactReport(p.title);
    body = await reportText(p, app.info);
    sentId = null;
    error = '';
    opened = true;
    dialog?.showModal();
  }

  async function send() {
    sending = true;
    error = '';
    try {
      sentId = await api.sendReport({ title, body, note, contact, language: i18n.lang });
      note = '';
    } catch (e) {
      error = tMessage(String(e));
    } finally {
      sending = false;
    }
  }
</script>

<div class="report">
  <span class="muted small">{t('report.lead')}</span>
  <button title={t('report.githubTitle')} onclick={() => reportOnGitHub(problem(), app.info)}>
    {t('report.github')}
  </button>
  <button title={t('report.directTitle')} onclick={open}>{t('report.direct')}</button>
</div>

<dialog bind:this={dialog} aria-label={t('report.dialogTitle')} onclose={() => (opened = false)}>
  {#if !opened}
    <!-- Nothing until it is opened. -->
  {:else if sentId !== null}
    <h2>{t('report.dialogTitle')}</h2>
    <p class="notice ok">{sentId ? t('report.sent', { id: sentId }) : t('report.sentNoId')}</p>
    <div class="actions">
      <button class="primary" onclick={() => dialog?.close()}>{t('common.close')}</button>
    </div>
  {:else}
    <h2>{t('report.dialogTitle')}</h2>
    <p class="small">{t('report.dialogText')}</p>
    <label>
      <span class="small strong">{t('report.details')}</span>
      <textarea class="details" bind:value={body} rows="10" spellcheck="false" disabled={sending}></textarea>
    </label>
    <label>
      <span class="small strong">{t('report.note')}</span>
      <textarea bind:value={note} rows="2" placeholder={t('report.notePlaceholder')} disabled={sending}></textarea>
    </label>
    <label>
      <span class="small strong">{t('report.contact')}</span>
      <input type="text" bind:value={contact} autocomplete="email" disabled={sending} />
      <span class="muted small">{t('report.contactNote')}</span>
    </label>
    {#if error}<p class="notice error">{error}</p>{/if}
    <div class="actions">
      <button onclick={() => dialog?.close()} disabled={sending}>{t('common.cancel')}</button>
      <button class="primary" onclick={send} disabled={sending || (!body.trim() && !note.trim())}>
        {sending ? t('report.sending') : t('report.send')}
      </button>
    </div>
  {/if}
</dialog>

<style>
  .report {
    display: flex;
    align-items: center;
    flex-wrap: wrap;
    gap: 8px;
  }

  dialog {
    width: min(640px, calc(100vw - 48px));
    max-height: calc(100vh - 48px);
    border: 1px solid var(--border);
    border-radius: var(--radius);
    background: var(--surface);
    color: var(--text);
    padding: 18px 20px;
  }

  dialog::backdrop {
    background: rgb(0 0 0 / 45%);
  }

  dialog[open] {
    display: flex;
    flex-direction: column;
    gap: 10px;
  }

  label {
    display: flex;
    flex-direction: column;
    gap: 4px;
  }

  .strong {
    font-weight: 600;
  }

  textarea,
  input {
    font: inherit;
    color: inherit;
    border: 1px solid var(--border);
    background: var(--surface);
    border-radius: 7px;
    padding: 6px 9px;
    resize: vertical;
  }

  textarea.details {
    font-family: ui-monospace, 'SF Mono', Menlo, Consolas, monospace;
    font-size: 12px;
    line-height: 1.45;
    background: var(--surface-2);
  }

  .actions {
    display: flex;
    justify-content: flex-end;
    gap: 8px;
  }
</style>
