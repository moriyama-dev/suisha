<script lang="ts">
  import { api, type FirmwareUpdate } from '$lib/api';
  import { t } from '$lib/i18n.svelte';
  import { app, op, runOp } from '$lib/state.svelte';

  const waiting = $derived(app.system?.firmware ?? []);
  const restart = $derived(app.system?.firmwareRestart ?? []);
  // The device whose update waits for a yes.
  let asked = $state('');

  function install(u: FirmwareUpdate) {
    asked = '';
    runOp(t('action.update-firmware'), () => api.updateFirmware(u.id), ['apt']);
  }
</script>

{#if restart.length}
  <div class="notice warn box">
    <strong>{t('system.restartTitle')}</strong>
    <p class="small">{t('firmware.restartText', { list: restart.join(', ') })}</p>
  </div>
{/if}

{#if waiting.length}
  <section class="notice box">
    <strong>{waiting.length === 1 ? t('firmware.one') : t('firmware.title', { n: waiting.length })}</strong>
    <p class="small muted">{t('firmware.text')}</p>
    <div class="list">
      {#each waiting as u (u.id)}
        <div class="row">
          <div class="main">
            <div class="name">
              {u.name}
              {#if u.restart}<span class="badge">{t('firmware.needsRestart')}</span>{/if}
            </div>
            {#if u.summary || u.vendor}<div class="desc">{u.summary || u.vendor}</div>{/if}
          </div>
          <span class="version">
            {#if u.version}{`${u.version} → `}{/if}<strong>{u.newVersion}</strong>
          </span>
          <button onclick={() => (asked = u.id)} disabled={op.running || asked === u.id}>
            {t('firmware.update')}
          </button>
        </div>
        {#if asked === u.id}
          <div class="notice warn confirm">
            <span class="small">{t('firmware.confirm', { name: u.name })}</span>
            <button class="primary" onclick={() => install(u)} disabled={op.running}>{t('firmware.confirmButton')}</button>
            <button onclick={() => (asked = '')}>{t('common.cancel')}</button>
          </div>
        {/if}
      {/each}
    </div>
  </section>
{/if}

<style>
  .box {
    display: grid;
    gap: 4px;
    margin: 8px 0;
    padding: 10px 14px;
  }

  .list {
    margin-top: 6px;
  }

  .confirm {
    display: flex;
    align-items: center;
    gap: 10px;
    padding: 10px 14px;
    border-radius: 0;
  }

  .confirm span {
    flex: 1;
  }
</style>
