import { invoke } from '@tauri-apps/api/core';
import type {
  AppConfig,
  AppInfo,
  AutostartStatus,
  GameIdentityConfig,
  IdentitySnapshot,
  LogEntry,
  MedalIntegration,
  RuntimeStatus,
  TestResult,
  UpdateInfo,
} from './types';

function call<T>(command: string, args?: Record<string, unknown>): Promise<T> {
  return invoke<T>(command, args);
}

export const api = {
  getConfig: () => call<AppConfig>('get_config'),
  saveConfig: (config: AppConfig) => call<AppConfig>('save_config', { config }),
  resetConfig: () => call<AppConfig>('reset_config'),
  getStatus: () => call<RuntimeStatus>('get_status'),
  setPresenceEnabled: (enabled: boolean) =>
    call<RuntimeStatus>('set_presence_enabled', { enabled }),
  setAutoDetection: (enabled: boolean) =>
    call<RuntimeStatus>('set_auto_detection', { enabled }),
  setDetectionInterval: (intervalMs: number) =>
    call<RuntimeStatus>('set_detection_interval', { intervalMs }),
  testDiscord: () => call<TestResult>('test_discord_connection'),
  previewActivity: () => call<TestResult>('preview_activity'),
  runTestSuite: () => call<TestResult[]>('run_test_suite'),
  listProcesses: () => call<string[]>('list_processes'),
  checkForUpdates: () => call<UpdateInfo>('check_for_updates'),
  installUpdate: () => call<void>('install_update'),
  getIdentity: () => call<IdentitySnapshot>('get_identity'),
  setIdentityEnabled: (enabled: boolean) =>
    call<RuntimeStatus>('set_identity_enabled', { enabled }),
  saveIdentityConfig: (identity: GameIdentityConfig) =>
    call<AppConfig>('save_identity_config', { identity }),
  startIdentitySession: () => call<RuntimeStatus>('start_identity_session'),
  stopIdentitySession: () => call<RuntimeStatus>('stop_identity_session'),
  checkMedal: () => call<MedalIntegration>('check_medal'),
  openMedalCapture: () => call<void>('open_medal_capture'),
  getLogs: (limit = 300) => call<LogEntry[]>('get_logs', { limit }),
  clearLogs: () => call<void>('clear_logs'),
  openLogsFolder: () => call<void>('open_logs_folder'),
  openConfigFolder: () => call<void>('open_config_folder'),
  getAutostartStatus: () => call<AutostartStatus>('get_autostart_status'),
  setAutostart: (enabled: boolean) => call<AutostartStatus>('set_autostart', { enabled }),
  getAppInfo: () => call<AppInfo>('get_app_info'),
  quitApp: () => call<void>('quit_app'),
  windowMinimize: () => call<void>('window_minimize'),
  windowToggleMaximize: () => call<boolean>('window_toggle_maximize'),
  windowIsMaximized: () => call<boolean>('window_is_maximized'),
  windowClose: () => call<void>('window_close'),
  windowShow: () => call<void>('window_show'),
};
