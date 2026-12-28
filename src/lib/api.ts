import { invoke } from '@tauri-apps/api/core';

export type ManagerId = 'apt' | 'snap' | 'flatpak' | 'brew' | 'brew-cask' | 'mas';

export interface Package {
  manager: ManagerId;
  id: string;
  name: string;
  version: string;
  newVersion: string;
  description: string;
  scope: string;
  origin: string;
  classic: boolean;
  /** apt: "phased" or "kept-back" when apt will not install the update yet. */
  held: string;
  /** Homebrew casks: the app on this Mac is the App Store's copy. */
  appStore?: boolean;
}

export interface PackageRef {
  manager: ManagerId;
  id: string;
  scope: string;
  origin: string;
  classic: boolean;
}

export interface AppInfo {
  version: string;
  os: 'linux' | 'macos';
  managers: ManagerId[];
  helpers: boolean;
  autoUpdateAllowed: boolean;
  /** "Update Suisha automatically" can be turned on here. */
  selfUpdateAuto: boolean;
  /** The check for updates after starting up can run here. */
  startupCheck: boolean;
}

export interface StepOutcome {
  managers: ManagerId[];
  packages: string[];
  success: boolean;
  cancelled: boolean;
  message: string;
  /** A known reason for the failure, or empty. */
  hint: Hint;
}

/** Reasons for a failure that the window explains in plain words. */
export type Hint = '' | 'app-management' | 'needs-password' | 'offline';

/** A problem report, as the person saw it before sending. */
export interface Report {
  title: string;
  body: string;
  note: string;
  contact: string;
  language: string;
}

export interface OpResult {
  success: boolean;
  cancelled: boolean;
  steps: StepOutcome[];
}

export interface AutoUpdate {
  enabled: boolean;
  frequency: 'hours' | 'daily' | 'weekly';
  everyHours: number;
  weekday: number;
  hour: number;
  minute: number;
  managers: ManagerId[];
  notify: boolean;
}

export interface Settings {
  autoUpdate: AutoUpdate;
  selfUpdateAuto: boolean;
  language: string;
  /** History entries older than this many days are deleted. null keeps them all; 0 keeps no history. */
  historyKeepDays: number | null;
  /** Check for updates a little after the computer starts or the user logs in. */
  startupCheck: boolean;
  /** The note about the check at startup was read. */
  startupCheckNoticed: boolean;
  /** After updating apt, remove the packages nothing needs any more. */
  aptAutoremove: boolean;
  /** Homebrew casks: also upgrade the apps that update themselves. */
  caskGreedy: boolean;
  /** Turned-off apt sources that are not mentioned any more, by id. */
  hiddenSources: string[];
}

export interface HistoryEntry {
  time: string;
  trigger: 'manual' | 'scheduled';
  action: 'install' | 'remove' | 'update' | 'update-all' | 'refresh' | 'clean-up' | 'add-flathub' | 'enable-sources' | 'update-firmware';
  managers: ManagerId[];
  packages: string[];
  success: boolean;
  message: string;
  hint?: Hint;
}

export interface SelfUpdate {
  current: string;
  latest: string;
  available: boolean;
  /** "apt" (Suisha package) or "brew" (Homebrew cask): Suisha can update itself. */
  channel: 'apt' | 'brew' | 'manual';
  releasesUrl: string;
  /** The daily update of Suisha may run without a password. */
  autoAllowed: boolean;
}

export interface SystemStatus {
  restartRequired: boolean;
  restartPackages: string[];
  unneeded: string[];
  flathubMissing: boolean;
  /** apt sources that are turned off while apps here have no source. */
  stoppedSources: StoppedSource[];
  /** Firmware updates that are waiting. */
  firmware: FirmwareUpdate[];
  /** Devices whose new firmware starts with the next restart. */
  firmwareRestart: string[];
  /** macOS: what Software Update has waiting. */
  osUpdates: OsUpdate[];
  /** macOS: installing system updates automatically is turned off. */
  osAutoInstallOff: boolean;
  /** macOS: the App Store's automatic updates are turned off. */
  appStoreAutoOff: boolean;
  /** macOS: App Store apps that are not listed, because mas is not installed. */
  appStoreUnlisted: string[];
  masInstallable: boolean;
}

export interface StoppedSource {
  id: string;
  name: string;
}

export interface CheckedSource extends StoppedSource {
  state: 'updates' | 'current' | 'unused' | 'not-ready' | 'failed';
  /** Packages on this computer that the source offers; newVersion is empty when nothing is newer. */
  packages: { id: string; version: string; newVersion: string }[];
  message: string;
}

export interface SourcesReport {
  sources: CheckedSource[];
  /** Installed packages that no source offers. */
  withoutSource: string[];
}

export interface FirmwareUpdate {
  id: string;
  name: string;
  vendor: string;
  version: string;
  newVersion: string;
  summary: string;
  urgency: string;
  restart: boolean;
}

export interface OsUpdate {
  title: string;
  version: string;
  /** Installing it restarts the Mac. */
  restart: boolean;
}

export interface PreviewEntry extends PackageRef {
  name: string;
  status: 'missing' | 'installed' | 'unavailable' | 'invalid';
}

export interface SetupPreview {
  exportedAt: string;
  entries: PreviewEntry[];
}

export const MANAGER_LABELS: Record<ManagerId, string> = {
  apt: 'APT',
  snap: 'Snap',
  flatpak: 'Flatpak',
  brew: 'Homebrew',
  'brew-cask': 'Homebrew Cask',
  mas: 'Mac App Store',
};

export const MANAGER_ORDER: ManagerId[] = ['apt', 'snap', 'flatpak', 'brew', 'brew-cask', 'mas'];

export function toRef(p: { manager: ManagerId; id: string; scope?: string; origin?: string; classic?: boolean }): PackageRef {
  return {
    manager: p.manager,
    id: p.id,
    scope: p.scope ?? '',
    origin: p.origin ?? '',
    classic: p.classic ?? false,
  };
}

export const api = {
  appInfo: () => invoke<AppInfo>('app_info'),
  listInstalled: (manager: ManagerId) => invoke<Package[]>('list_installed', { manager }),
  listUpdates: (manager: ManagerId) => invoke<Package[]>('list_updates', { manager }),
  search: (manager: ManagerId, query: string) => invoke<Package[]>('search', { manager, query }),
  runAction: (action: 'install' | 'remove' | 'update', packages: PackageRef[]) =>
    invoke<OpResult>('run_action', { action, packages }),
  updateAll: (managers: ManagerId[]) => invoke<OpResult>('update_all', { managers }),
  refresh: () => invoke<OpResult>('refresh'),
  exportSetup: (path: string) => invoke<number>('export_setup', { path }),
  readSetup: (path: string) => invoke<SetupPreview>('read_setup', { path }),
  getSettings: () => invoke<Settings>('get_settings'),
  saveSettings: (settings: Settings) =>
    invoke<{ settings: Settings; warning: string | null }>('save_settings', { settings }),
  setLanguage: (language: string) => invoke<void>('set_language', { language }),
  grantAutoUpdateAccess: () => invoke<boolean>('grant_auto_update_access'),
  getHistory: () => invoke<HistoryEntry[]>('get_history'),
  setHistoryKeepDays: (days: number | null) => invoke<Settings>('set_history_keep_days', { days }),
  checkSelfUpdate: () => invoke<SelfUpdate>('check_self_update'),
  updateSelf: () => invoke<OpResult>('update_self'),
  setSelfUpdateAuto: (enabled: boolean) => invoke<Settings>('set_self_update_auto', { enabled }),
  setStartupCheck: (enabled: boolean) => invoke<Settings>('set_startup_check', { enabled }),
  setAptAutoremove: (enabled: boolean) => invoke<Settings>('set_apt_autoremove', { enabled }),
  setCaskGreedy: (enabled: boolean) => invoke<Settings>('set_cask_greedy', { enabled }),
  openSoftwareUpdate: () => invoke<void>('open_software_update'),
  openAppStore: () => invoke<void>('open_app_store'),
  dismissStartupNotice: () => invoke<Settings>('dismiss_startup_notice'),
  systemStatus: () => invoke<SystemStatus>('system_status'),
  cleanUp: () => invoke<OpResult>('clean_up'),
  addFlathub: () => invoke<OpResult>('add_flathub'),
  checkSources: () => invoke<SourcesReport>('check_sources'),
  enableSources: (ids: string[]) => invoke<OpResult>('enable_sources', { ids }),
  hideStoppedSources: () => invoke<Settings>('hide_stopped_sources'),
  updateFirmware: (id: string) => invoke<OpResult>('update_firmware', { id }),
  restartApp: () => invoke<void>('restart_app'),
  openAppManagement: () => invoke<void>('open_app_management'),
  redactReport: (text: string) => invoke<string>('redact_report', { text }),
  sendReport: (report: Report) => invoke<string>('send_report', { report }),
};
