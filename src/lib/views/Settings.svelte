<script lang="ts">
  import { api } from '$lib/api';
  import AutoUpdate from '$lib/components/AutoUpdate.svelte';
  import { t, tMessage } from '$lib/i18n.svelte';
  import { app, loadUpdates, managers } from '$lib/state.svelte';

  let switching = $state(false);
  let message = $state<{ cls: string; text: string } | null>(null);

  // Removing unneeded packages is for apt only.
  const hasApt = $derived(managers().includes('apt'));
  // Apps that update themselves are a matter for Homebrew casks only.
  const hasCasks = $derived(managers().includes('brew-cask'));

  let switchingCasks = $state(false);
  let casksMessage = $state<{ cls: string; text: string } | null>(null);

  async function setCaskGreedy(enabled: boolean) {
    switchingCasks = true;
    casksMessage = null;
    try {
      app.settings = await api.setCaskGreedy(enabled);
      casksMessage = { cls: 'ok', text: enabled ? t('casks.onDone') : t('casks.offDone') };
      await loadUpdates(['brew-cask']);
    } catch (e) {
      casksMessage = { cls: 'error', text: tMessage(String(e)) };
    } finally {
      switchingCasks = false;
    }
  }

  async function setCleanup(enabled: boolean) {
    switching = true;
    message = null;
    try {
      app.settings = await api.setAptAutoremove(enabled);
      message = { cls: 'ok', text: enabled ? t('cleanup.onDone') : t('cleanup.offDone') };
    } catch (e) {
      message = { cls: 'error', text: tMessage(String(e)) };
    } finally {
      switching = false;
    }
  }
</script>

<header class="top">
  <h1>{t('settings.title')}</h1>
</header>

<AutoUpdate mode="settings" />

{#if hasApt && app.settings}
  <section class="card" aria-labelledby="cleanup-title">
    <h2 id="cleanup-title">{t('cleanup.title')}</h2>
    <label class="check">
      <input
        type="checkbox"
        checked={app.settings.aptAutoremove}
        disabled={switching}
        onchange={(e) => setCleanup(e.currentTarget.checked)}
      />
      <strong>{t('cleanup.label')}</strong>
      {#if switching}<span class="spinner"></span>{/if}
    </label>
    <p class="muted small">{t('cleanup.text')}</p>
    {#if message}
      <p class="notice {message.cls} small">{message.text}</p>
    {/if}
  </section>
{/if}

{#if hasCasks && app.settings}
  <section class="card" aria-labelledby="casks-title">
    <h2 id="casks-title">{t('casks.title')}</h2>
    <label class="check">
      <input
        type="checkbox"
        checked={app.settings.caskGreedy}
        disabled={switchingCasks}
        onchange={(e) => setCaskGreedy(e.currentTarget.checked)}
      />
      <strong>{t('casks.label')}</strong>
      {#if switchingCasks}<span class="spinner"></span>{/if}
    </label>
    <p class="muted small">{t('casks.text')}</p>
    {#if casksMessage}
      <p class="notice {casksMessage.cls} small">{casksMessage.text}</p>
    {/if}
  </section>
{/if}

<style>
  .top {
    margin-bottom: 18px;
  }

  .card {
    background: var(--surface);
    border: 1px solid var(--border);
    border-radius: 14px;
    box-shadow: var(--shadow);
    padding: 18px 22px;
    display: grid;
    gap: 6px;
  }

  h2 {
    margin: 0 0 6px;
    font-size: 16px;
  }

  .card p {
    margin: 0;
  }

  .check {
    display: flex;
    align-items: center;
    gap: 6px;
  }
</style>
