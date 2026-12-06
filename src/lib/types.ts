export type SectionId =
  | 'dashboard'
  | 'game-identity'
  | 'discord'
  | 'detection'
  | 'test-center'
  | 'settings'
  | 'about';

export type LogLevel = 'error' | 'warn' | 'info' | 'debug' | 'trace';
export type Language = 'en' | 'es';
export type TestStatus = 'passed' | 'failed' | 'unavailable' | 'skipped';
export type ToastKind = 'success' | 'error' | 'info';

export interface DiscordConfig {
  applicationId: string;
  activityName: string;
  details: string;
  state: string;
  largeImage: string;
  largeText: string;
  smallImage: string;
  smallText: string;
  showTimestamp: boolean;
  serverUrl: string;
  serverLabel: string;
}

export interface DetectionConfig {
  intervalMs: number;
  autoDetection: boolean;
}

export interface CaptureConfig {
  autoStartSession: boolean;
  preferMedal: boolean;
  captureMode: 'auto' | 'medal' | 'desktop';
}

export interface GameIdentityConfig {
  enabled: boolean;
  identityId: string;
  gameName: string;
  processName: string;
  discord: DiscordConfig;
  capture: CaptureConfig;
}

export interface AppearanceConfig {
  accent: string;
  reducedEffects: boolean;
}

export interface AppConfig {
  discord: DiscordConfig;
  detection: DetectionConfig;
  gameIdentity: GameIdentityConfig;
  appearance: AppearanceConfig;
  language: Language;
  presenceEnabled: boolean;
  minimizeToTray: boolean;
  startWithWindows: boolean;
  launchMinimized: boolean;
  logLevel: LogLevel;
}

export interface ProcessStatus {
  running: boolean;
  pid: number | null;
  name: string | null;
  lastCheckedAt: number | null;
  sessionStartedAt: number | null;
  sessionEndedAt: number | null;
  sessionPid: number | null;
  sessionCount: number;
}

export interface DiscordStatus {
  connected: boolean;
  applicationId: string | null;
  connectedAt: number | null;
  lastError: string | null;
  userName: string | null;
}

export interface PresenceStatus {
  enabled: boolean;
  active: boolean;
  updatedAt: number | null;
  lastError: string | null;
}

export interface MonitorStatus {
  running: boolean;
  paused: boolean;
  intervalMs: number;
}

export type IntegrationState = 'connected' | 'unavailable' | 'unknown' | 'unsupported';
export type IdentityState = 'disabled' | 'armed' | 'processRunning' | 'sessionActive';

export interface MedalIntegration {
  state: IntegrationState;
  installed: boolean;
  running: boolean;
  pid: number | null;
  detail: string;
}

export interface CaptureAvailability {
  medal: IntegrationState;
  desktop: IntegrationState;
  window: IntegrationState;
  note: string;
}

export interface IdentitySnapshot {
  identityId: string;
  gameName: string;
  processName: string;
  enabled: boolean;
  state: IdentityState;
  processRunning: boolean;
  processPid: number | null;
  sessionState: string;
  sessionStartedAt: number | null;
  sessionEndedAt: number | null;
  sessionCount: number;
  discordConfigured: boolean;
  discordConnected: boolean;
  medal: MedalIntegration;
  capture: CaptureAvailability;
  lastError: string | null;
}

export interface UpdateInfo {
  currentVersion: string;
  latestVersion: string;
  updateAvailable: boolean;
  releaseUrl: string;
  notes: string;
  assetName: string | null;
  assetUrl: string | null;
  publishedAt: string | null;
}

export interface RuntimeStatus {
  process: ProcessStatus;
  discord: DiscordStatus;
  presence: PresenceStatus;
  monitor: MonitorStatus;
  identity: IdentitySnapshot;
  version: string;
}

export interface TestResult {
  id: string;
  label: string;
  status: TestStatus;
  detail: string;
  durationMs: number;
}

export interface LogEntry {
  id: number;
  timestamp: string;
  level: LogLevel;
  component: string;
  message: string;
}

export interface AutostartStatus {
  enabled: boolean;
  supported: boolean;
  command: string | null;
}

export interface AppInfo {
  name: string;
  version: string;
  tauriVersion: string;
  buildProfile: string;
  platform: string;
  architecture: string;
  dataDir: string;
  logDir: string;
  license: string;
}

export interface Toast {
  id: number;
  kind: ToastKind;
  title: string;
  message?: string;
}

export interface WindowState {
  maximized: boolean;
}
