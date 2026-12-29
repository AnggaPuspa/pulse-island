export type PillAnchor = "center" | "top-right";
export type PanelTrigger = "hover" | "click";

export interface ModuleToggles {
  media: boolean;
  agents: boolean;
  notes: boolean;
  status: boolean;
  clipboard: boolean;
  timer: boolean;
  shelf: boolean;
  routines: boolean;
  monitor: boolean;
}

export interface MonitorPanelMetrics {
  cpu: boolean;
  memory: boolean;
  gpu: boolean;
  network: boolean;
  disks: boolean;
  battery: boolean;
  processes: boolean;
  temps: boolean;
}

export interface MonitorCollapsedMetrics {
  cpu: boolean;
  memory: boolean;
  gpu: boolean;
  down: boolean;
  up: boolean;
  battery: boolean;
}

export interface MonitorSettings {
  panel: MonitorPanelMetrics;
  collapsed: MonitorCollapsedMetrics;
  selectedGpuLuid: string;
  collapsedIntervalMs: number;
}

export interface AppSettings {
  anchor: PillAnchor;
  topOffsetPx: number;
  panelTrigger: PanelTrigger;
  noteShortcut: string;
  panelShortcut: string;
  secondBrainUrl: string;
  defaultBank: string;
  dashboardUrl: string;
  statusSecondBrainUrl: string;
  statusDriveUrl: string;
  statusReminderUrl: string;
  reminderApiUrl: string;
  hookPort: number;
  timerSound: boolean;
  doNotDisturb: boolean;
  transparentTaskbar: boolean;
  modules: ModuleToggles;
  monitor: MonitorSettings;
}

export function defaultMonitorSettings(): MonitorSettings {
  return {
    panel: {
      cpu: true,
      memory: true,
      gpu: true,
      network: true,
      disks: true,
      battery: true,
      processes: true,
      temps: false,
    },
    collapsed: {
      cpu: false,
      memory: false,
      gpu: false,
      down: false,
      up: false,
      battery: false,
    },
    selectedGpuLuid: "",
    collapsedIntervalMs: 2500,
  };
}

export function defaultSettings(): AppSettings {
  return {
    anchor: "center",
    topOffsetPx: 8,
    panelTrigger: "click",
    noteShortcut: "Ctrl+Shift+Space",
    panelShortcut: "Ctrl+Shift+Period",
    secondBrainUrl: "",
    defaultBank: "personal",
    dashboardUrl: "",
    statusSecondBrainUrl: "",
    statusDriveUrl: "",
    statusReminderUrl: "",
    reminderApiUrl: "",
    hookPort: 17321,
    timerSound: false,
    doNotDisturb: false,
    transparentTaskbar: true,
    modules: {
      media: true,
      agents: true,
      notes: true,
      status: true,
      clipboard: true,
      timer: true,
      shelf: true,
      routines: true,
      monitor: true,
    },
    monitor: defaultMonitorSettings(),
  };
}
