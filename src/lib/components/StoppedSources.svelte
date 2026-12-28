<script lang="ts">
  import { api, type CheckedSource, type SourcesReport } from '$lib/api';
  import { t, type Key } from '$lib/i18n.svelte';
  import { app, loadSystem, op, runOp } from '$lib/state.svelte';

  const SHOW = 6;
  const stopped = $derived(app.system?.stoppedSources ?? []);
  let report = $state<SourcesReport | null>(null);
  let checking = $state(false);
  let error = $state('');

  // The report also has the sources the person has hidden.
  const sources = $derived((report?.sources ?? []).filter((s) => stopped.some((o) => o.id === s.id)));
  const useful = $derived(sources.filter((s) => s.state === 'updates' || s.state === 'current'));

  async function check() {
    checking = true;
    error = '';
    try {
      report = await api.checkSources();
    } catch (e) {
      error = String(e);
    } finally {
      checking = false;
    }
  }

  async function enable(list: CheckedSource[]) {
    const ids = list.map((s) => s.id);
    await runOp(t('action.enable-sources'), () => api.enableSources(ids), ['apt']);
    // What is left, and anything that could not be turned on.
    if (app.system?.stoppedSources.length) await check();
  }

  async function hide() {
    error = '';
    try {
      app.settings = await api.hideStoppedSources();
      await loadSystem();
    } catch (e) {
      error = String(e);
    }
  }

  function shorten(list: string[]): string {
    const shown = list.slice(0, SHOW).join(', ');
    return list.length > SHOW ? `${shown}, ${t('system.more', { n: list.length - SHOW })}` : shown;
  }
</script>

{#if stopped.length}
  <section class="notice warn box">
    <div class="head">
      <div class="text">
        <strong>{t('sources.title')}</strong>
        <p class="small">
          {stopped.length === 1 ? t('sources.textOne') : t('sources.text', { n: stopped.length })}
          {#if !report}{shorten(stopped.map((s) => s.name))}{/if}
        </p>
      </div>
      {#if !report}
        <button onclick={check} disabled={checking || op.running}>
          {#if checking}<span class="spinner"></span>{/if}
          {t('sources.check')}
        </button>
      {:else if useful.length > 1}
        <button class="primary" onclick={() => enable(useful)} disabled={checking || op.running}>
          {t('sources.enableAll', { n: useful.length })}
        </button>
      {/if}
      <button class="link" onclick={hide} disabled={checking || op.running}>{t('sources.hide')}</button>
    </div>
    {#if error}<p class="small">{error}</p>{/if}
    {#if report}
      <div class="list">
        {#each sources as s (s.id)}
          {@const newer = s.packages.filter((p) => p.newVersion)}
          <div class="row">
            <div class="main">
              <div class="name">{s.name}</div>
              <div class="desc">{t(`sources.state.${s.state}` as Key)}</div>
              {#each newer.slice(0, SHOW) as p (p.id)}
                <div class="desc">{p.id}: {p.version} → <strong>{p.newVersion}</strong></div>
              {/each}
              {#if newer.length > SHOW}
                <div class="desc">{t('system.more', { n: newer.length - SHOW })}</div>
              {/if}
              {#if s.state === 'failed'}<div class="desc message">{s.message}</div>{/if}
            </div>
            {#if s.state === 'updates' || s.state === 'current'}
              <button onclick={() => enable([s])} disabled={checking || op.running}>{t('sources.enable')}</button>
            {/if}
          </div>
        {/each}
      </div>
      {#if report.withoutSource.length}
        <p class="small">{t('sources.without', { list: report.withoutSource.join(', ') })}</p>
      {/if}
    {/if}
  </section>
{/if}

<style>
  .box {
    display: grid;
    gap: 10px;
    margin: 8px 0;
    padding: 10px 14px;
  }

  .head {
    display: flex;
    align-items: center;
    gap: 14px;
  }

  .text {
    flex: 1;
    min-width: 0;
    display: grid;
    gap: 2px;
  }

  .text p {
    overflow-wrap: anywhere;
  }

  .list {
    color: var(--text);
  }

  .desc {
    white-space: normal;
    overflow-wrap: anywhere;
  }

  .message {
    white-space: pre-wrap;
  }
</style>
