import { listen, type UnlistenFn } from '@tauri-apps/api/event';
import { api } from './api';
import { errorMessage } from './format';
import type {
  AppConfig,
  AppInfo,
  AutostartStatus,
  GameIdentityConfig,
  LogEntry,
  RuntimeStatus,
  SectionId,
  TestResult,
  Toast,
  ToastKind,
  UpdateInfo,
} from './types';

class AbjStore {
  config = $state<AppConfig | null>(null);
  status = $state<RuntimeStatus | null>(null);
  appInfo = $state<AppInfo | null>(null);
  autostart = $state<AutostartStatus | null>(null);
  logs = $state<LogEntry[]>([]);
  activeSection = $state<SectionId>('dashboard');
  logsOpen = $state(false);
  ready = $state(false);
  startupError = $state<string | null>(null);
  toasts = $state<Toast[]>([]);
  busy = $state<Record<string, boolean>>({});
  lastTestResults = $state<TestResult[]>([]);
  testRunning = $state(false);
  updateInfo = $state<UpdateInfo | null>(null);
  updateChecking = $state(false);

  private unlisten: UnlistenFn[] = [];
  private initPromise: Promise<void> | null = null;
  private toastId = 0;

  get processOnline(): boolean {
    return this.status?.process.running ?? false;
  }

  get presenceActive(): boolean {
    return this.status?.presence.active ?? false;
  }

  get discordConnected(): boolean {
    return this.status?.discord.connected ?? false;
  }

  async init(): Promise<void> {
    if (this.initPromise) return this.initPromise;
    this.initPromise = this.bootstrap();
    return this.initPromise;
  }

  private async bootstrap(): Promise<void> {
    try {
      const [config, status, autostart, appInfo] = await Promise.all([
        api.getConfig(),
        api.getStatus(),
        api.getAutostartStatus(),
        api.getAppInfo(),
      ]);
      this.config = config;
      this.status = status;
      this.autostart = autostart;
      this.appInfo = appInfo;

      this.unlisten.push(
        await listen<RuntimeStatus>('abj://status', (event) => {
          this.status = event.payload;
        }),
      );
      this.unlisten.push(
        await listen<AppConfig>('abj://config', (event) => {
          this.config = event.payload;
        }),
      );
      this.unlisten.push(
        await listen<LogEntry>('abj://log', (event) => {
          this.logs = [event.payload, ...this.logs].slice(0, 500);
        }),
      );
      this.unlisten.push(
        await listen<string>('abj://navigate', (event) => {
          const section = event.payload as SectionId;
          if (
            [
              'dashboard',
              'game-identity',
              'discord',
              'detection',
              'test-center',
              'settings',
              'about',
            ].includes(section)
          ) {
            this.activeSection = section;
          }
        }),
      );
      this.ready = true;
    } catch (error) {
      this.startupError = errorMessage(error);
    }
  }

  async dispose(): Promise<void> {
    for (const unlisten of this.unlisten) unlisten();
    this.unlisten = [];
  }

  setSection(section: SectionId): void {
    this.activeSection = section;
  }

  notify(kind: ToastKind, title: string, message?: string): void {
    const id = ++this.toastId;
    this.toasts = [...this.toasts, { id, kind, title, message }];
    window.setTimeout(() => {
      this.toasts = this.toasts.filter((toast) => toast.id !== id);
    }, 4_200);
  }

  dismissToast(id: number): void {
    this.toasts = this.toasts.filter((toast) => toast.id !== id);
  }

  isBusy(key: string): boolean {
    return this.busy[key] ?? false;
  }

  private async withBusy<T>(key: string, action: () => Promise<T>): Promise<T | null> {
    this.busy = { ...this.busy, [key]: true };
    try {
      return await action();
    } catch (error) {
      this.notify('error', 'Action failed', errorMessage(error));
      return null;
    } finally {
      const next = { ...this.busy };
      delete next[key];
      this.busy = next;
    }
  }

  async saveConfig(config: AppConfig): Promise<boolean> {
    const result = await this.withBusy('config', () => api.saveConfig(config));
    if (!result) return false;
    this.config = result;
    this.autostart = await api.getAutostartStatus().catch(() => this.autostart);
    this.notify('success', 'Configuration saved');
    return true;
  }

  async resetConfig(): Promise<void> {
    const result = await this.withBusy('reset', () => api.resetConfig());
    if (!result) return;
    this.config = result;
    this.autostart = await api.getAutostartStatus().catch(() => this.autostart);
    this.notify('info', 'Configuration restored', 'All preferences were reset to their defaults.');
  }

  async togglePresence(): Promise<void> {
    const enabled = !(this.config?.presenceEnabled ?? false);
    const result = await this.withBusy('presence', () => api.setPresenceEnabled(enabled));
    if (result) this.status = result;
  }

  async setIdentityEnabled(enabled: boolean): Promise<void> {
    const result = await this.withBusy('identity', () => api.setIdentityEnabled(enabled));
    if (result) {
      this.status = result;
      if (this.config) {
        this.config = {
          ...this.config,
          gameIdentity: { ...this.config.gameIdentity, enabled },
        };
      }
      this.notify(
        enabled ? 'success' : 'info',
        enabled ? 'Game identity activated' : 'Game identity deactivated',
      );
    }
  }

  async saveIdentityConfig(identity: GameIdentityConfig): Promise<boolean> {
    const result = await this.withBusy('identity-config', () => api.saveIdentityConfig(identity));
    if (!result) return false;
    this.config = result;
    this.notify('success', 'Game identity saved');
    return true;
  }

  async startIdentitySession(): Promise<void> {
    const result = await this.withBusy('session-start', () => api.startIdentitySession());
    if (result) {
      this.status = result;
      this.notify('success', 'Session request sent', 'The engine will start the session.');
    }
  }

  async stopIdentitySession(): Promise<void> {
    const result = await this.withBusy('session-stop', () => api.stopIdentitySession());
    if (result) {
      this.status = result;
      this.notify('info', 'Session stopped', 'Discord presence was cleared.');
    }
  }

  async checkUpdates(): Promise<void> {
    if (this.updateChecking) return;
    this.updateChecking = true;
    try {
      const info = await api.checkForUpdates();
      this.updateInfo = info;
      this.notify(
        info.updateAvailable ? 'info' : 'success',
        info.updateAvailable
          ? `ABJ ${info.latestVersion} is available`
          : 'ABJ is up to date',
      );
    } catch (error) {
      this.notify('error', 'Could not check for updates', errorMessage(error));
    } finally {
      this.updateChecking = false;
    }
  }

  async installUpdate(): Promise<void> {
    if (!this.updateInfo?.updateAvailable) return;
    try {
      await api.installUpdate();
      this.notify('info', 'Updating ABJ', 'The application will restart with the new version.');
    } catch (error) {
      this.notify('error', 'Update failed', errorMessage(error));
    }
  }

  async checkMedal(): Promise<void> {    const result = await this.withBusy('medal', () => api.checkMedal());
    if (!result) return;
    this.notify(
      result.running ? 'success' : result.installed ? 'info' : 'error',
      result.running
        ? 'Medal is running'
        : result.installed
          ? 'Medal is installed but not running'
          : 'Medal was not found',
      result.detail,
    );
  }

  async openMedalCapture(): Promise<void> {
    try {
      await api.openMedalCapture();
      this.notify('info', 'Opening Medal', 'Desktop capture was requested in Medal.');
    } catch (error) {
      this.notify('error', 'Could not open Medal', errorMessage(error));
    }
  }

  async setAutoDetection(enabled: boolean): Promise<void> {
    const result = await this.withBusy('detection', () => api.setAutoDetection(enabled));
    if (result) {
      this.status = result;
      if (this.config) {
        this.config = {
          ...this.config,
          detection: { ...this.config.detection, autoDetection: enabled },
        };
      }
    }
  }

  async setDetectionInterval(intervalMs: number): Promise<void> {
    const result = await this.withBusy('interval', () => api.setDetectionInterval(intervalMs));
    if (result) {
      this.status = result;
      if (this.config) {
        this.config = {
          ...this.config,
          detection: { ...this.config.detection, intervalMs },
        };
      }
    }
  }

  async setAutostart(enabled: boolean): Promise<void> {
    const result = await this.withBusy('autostart', () => api.setAutostart(enabled));
    if (!result) return;
    this.autostart = result;
    if (this.config) this.config = { ...this.config, startWithWindows: result.enabled };
    this.notify(
      result.enabled ? 'success' : 'info',
      result.enabled ? 'Autostart enabled' : 'Autostart disabled',
    );
  }

  async testDiscord(): Promise<void> {
    const result = await this.withBusy('discord-test', () => api.testDiscord());
    if (!result) return;
    this.notify(
      result.status === 'passed' ? 'success' : 'error',
      result.status === 'passed' ? 'Discord handshake verified' : 'Discord test failed',
      result.detail,
    );
  }

  async previewActivity(): Promise<void> {
    const result = await this.withBusy('preview', () => api.previewActivity());
    if (!result) return;
    this.notify(
      result.status === 'passed' ? 'success' : result.status === 'unavailable' ? 'info' : 'error',
      result.status === 'passed' ? 'Activity preview finished' : 'Activity preview',
      result.detail,
    );
  }

  async runTestSuite(): Promise<void> {
    if (this.testRunning) return;
    this.testRunning = true;
    this.busy = { ...this.busy, 'test-suite': true };
    try {
      this.lastTestResults = await api.runTestSuite();
      const failed = this.lastTestResults.filter((test) => test.status === 'failed').length;
      this.notify(
        failed > 0 ? 'error' : 'success',
        failed > 0 ? `${failed} test${failed === 1 ? '' : 's'} failed` : 'Test suite completed',
        'Review each stage for verified results.',
      );
    } catch (error) {
      this.notify('error', 'Test suite failed to run', errorMessage(error));
    } finally {
      this.testRunning = false;
      const next = { ...this.busy };
      delete next['test-suite'];
      this.busy = next;
    }
  }

  async refreshLogs(): Promise<void> {
    try {
      this.logs = await api.getLogs(400);
    } catch (error) {
      this.notify('error', 'Could not load logs', errorMessage(error));
    }
  }

  async openLogs(): Promise<void> {
    this.logsOpen = true;
    await this.refreshLogs();
  }

  async clearLogs(): Promise<void> {
    try {
      await api.clearLogs();
      this.logs = [];
      this.notify('info', 'Logs cleared');
    } catch (error) {
      this.notify('error', 'Could not clear logs', errorMessage(error));
    }
  }

  async openLogsFolder(): Promise<void> {
    try {
      await api.openLogsFolder();
    } catch (error) {
      this.notify('error', 'Could not open the logs folder', errorMessage(error));
    }
  }

  async openConfigFolder(): Promise<void> {
    try {
      await api.openConfigFolder();
    } catch (error) {
      this.notify('error', 'Could not open the data folder', errorMessage(error));
    }
  }

  async refreshAutostart(): Promise<void> {
    try {
      this.autostart = await api.getAutostartStatus();
    } catch {
      this.autostart = { enabled: false, supported: false, command: null };
    }
  }

  async quit(): Promise<void> {
    try {
      await api.quitApp();
    } catch (error) {
      this.notify('error', 'Could not quit cleanly', errorMessage(error));
    }
  }
}

export const app = new AbjStore();
