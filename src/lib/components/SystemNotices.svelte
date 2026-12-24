<script lang="ts">
  import { api } from '$lib/api';
  import { t } from '$lib/i18n.svelte';
  import { app, loadInfo, loadInstalled, loadUpdates, op, runOp } from '$lib/state.svelte';

  const SHOW = 6;
  const s = $derived(app.system);

  function names(list: string[]): string {
    const shown = list.slice(0, SHOW).join(', ');
    return list.length > SHOW ? `${shown}, ${t('system.more', { n: list.length - SHOW })}` : shown;
  }

  // mas is a Homebrew formula. Once it is there, the App Store becomes one
  // more place to list, so the available managers are read again.
  async function installMas() {
    const mas = { manager: 'brew' as const, id: 'mas', scope: '', origin: '', classic: false };
    const result = await runOp(t('action.install'), () => api.runAction('install', [mas]), ['brew']);
    if (result?.success) {
      await loadInfo();
      await Promise.all([loadUpdates(['mas']), loadInstalled(['mas'])]);
    }
  }
</script>

{#if s && (s.restartRequired || s.unneeded.length || s.flathubMissing || s.osUpdates.length || s.osAutoInstallOff || s.appStoreAutoOff || (s.appStoreUnlisted.length && s.masInstallable))}
  <div class="notices">
    {#if s.restartRequired}
      <div class="notice warn item">
        <div class="text">
          <strong>{t('system.restartTitle')}</strong>
          <p class="small">
            {s.restartPackages.length
              ? t('system.restartText', { list: names(s.restartPackages) })
              : t('system.restartTextPlain')}
          </p>
        </div>
      </div>
    {/if}
    {#if s.unneeded.length}
      <div class="notice item">
        <div class="text">
          <strong>
            {s.unneeded.length === 1 ? t('system.unneededOne') : t('system.unneededTitle', { n: s.unneeded.length })}
          </strong>
          <p class="small muted">{t('system.unneededText', { list: names(s.unneeded) })}</p>
        </div>
        <button onclick={() => runOp(t('action.clean-up'), () => api.cleanUp(), ['apt'])} disabled={op.running}>
          {t('system.cleanUp')}
        </button>
      </div>
    {/if}
    {#if s.osUpdates.length}
      <div class="notice warn item">
        <div class="text">
          <strong>
            {s.osUpdates.length === 1 ? t('system.osOne') : t('system.osTitle', { n: s.osUpdates.length })}
          </strong>
          <p class="small">
            {t('system.osText', { list: names(s.osUpdates.map((u) => u.title)) })}
            {#if s.osUpdates.some((u) => u.restart)}{t('system.osRestart')}{/if}
          </p>
        </div>
        <button onclick={() => api.openSoftwareUpdate()}>{t('system.openSoftwareUpdate')}</button>
      </div>
    {/if}
    {#if s.osAutoInstallOff}
      <div class="notice item">
        <div class="text">
          <strong>{t('system.osAutoTitle')}</strong>
          <p class="small muted">{t('system.osAutoText')}</p>
        </div>
        <button onclick={() => api.openSoftwareUpdate()}>{t('system.openSoftwareUpdate')}</button>
      </div>
    {/if}
    {#if s.appStoreAutoOff}
      <div class="notice item">
        <div class="text">
          <strong>{t('system.storeAutoTitle')}</strong>
          <p class="small muted">{t('system.storeAutoText')}</p>
        </div>
        <button onclick={() => api.openAppStore()}>{t('system.openAppStore')}</button>
      </div>
    {/if}
    {#if s.appStoreUnlisted.length && s.masInstallable}
      <div class="notice item">
        <div class="text">
          <strong>
            {s.appStoreUnlisted.length === 1
              ? t('system.masOne')
              : t('system.masTitle', { n: s.appStoreUnlisted.length })}
          </strong>
          <p class="small muted">{t('system.masText', { list: names(s.appStoreUnlisted) })}</p>
        </div>
        <button onclick={installMas} disabled={op.running}>{t('system.installMas')}</button>
      </div>
    {/if}
    {#if s.flathubMissing}
      <div class="notice item">
        <div class="text">
          <strong>{t('system.flathubTitle')}</strong>
          <p class="small muted">{t('system.flathubText')}</p>
        </div>
        <button onclick={() => runOp(t('action.add-flathub'), () => api.addFlathub(), ['flatpak'])} disabled={op.running}>
          {t('system.addFlathub')}
        </button>
      </div>
    {/if}
  </div>
{/if}

<style>
  .notices {
    display: grid;
    gap: 8px;
    margin: 14px 0 6px;
  }

  .item {
    display: flex;
    align-items: center;
    gap: 14px;
    padding: 10px 14px;
  }

  .text {
    flex: 1;
    min-width: 0;
    display: grid;
    gap: 2px;
  }
</style>
