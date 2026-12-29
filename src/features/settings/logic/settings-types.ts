export type PillAnchor = "center" | "top-right";
export type IslandStyle = "notch" | "capsule";
export type PanelTrigger = "hover" | "click";
export type WeekStart = "monday" | "sunday";
export type CompletedTodoMode = "keep" | "bottom" | "hide";
export type NoticeAppRule = "allow" | "silent" | "ignore";
export type AgentToolMode = "answer" | "notify";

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
  planner: boolean;
  notices: boolean;
  aiUsage: boolean;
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

export interface PlannerSettings {
  weekStartsOn: WeekStart;
  completedTodoMode: CompletedTodoMode;
  carryOverTodos: boolean;
  defaultSnoozeMinutes: number;
  showInCollapsed: boolean;
}

export interface NoticesSettings {
  toastDurationSec: number;
  showAppIcon: boolean;
  paused: boolean;
  saveHistory: boolean;
  historyLimit: number;
  appRules: Record<string, NoticeAppRule>;
}

export interface AgentsSettings {
  toolModes: Record<string, AgentToolMode>;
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
  launchAtStartup: boolean;
  reserveTopSpace: boolean;
  islandStyle: IslandStyle;
  modules: ModuleToggles;
  monitor: MonitorSettings;
  planner: PlannerSettings;
  notices: NoticesSettings;
  agents: AgentsSettings;
}

export function defaultNoticesSettings(): NoticesSettings {
  return {
    toastDurationSec: 3,
    showAppIcon: true,
    paused: false,
    saveHistory: true,
    historyLimit: 200,
    appRules: {},
  };
}

export function defaultAgentsSettings(): AgentsSettings {
  return {
    toolModes: {
      "claude-code": "answer",
      codex: "notify",
      cursor: "notify",
      kiro: "notify",
      grok: "notify",
    },
  };
}

export function defaultMonitorSettings(): MonitorSettings {
  return {
    panel: {
      cpu: true, memory: true, gpu: true, network: true,
      disks: true, battery: true, processes: true, temps: false,
    },
    collapsed: {
      cpu: false, memory: false, gpu: false, down: false, up: false, battery: false,
    },
    selectedGpuLuid: "",
    collapsedIntervalMs: 2500,
  };
}

export function defaultPlannerSettings(): PlannerSettings {
  return {
    weekStartsOn: "monday",
    completedTodoMode: "bottom",
    carryOverTodos: true,
    defaultSnoozeMinutes: 10,
    showInCollapsed: true,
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
    timerSound: true,
    doNotDisturb: false,
    transparentTaskbar: true,
    launchAtStartup: true,
    reserveTopSpace: true,
    islandStyle: "notch",
    modules: {
      media: true, agents: true, notes: true, status: true,
      clipboard: true, timer: true, shelf: true, routines: true,
      monitor: true, planner: true, notices: true, aiUsage: true,
    },
    monitor: defaultMonitorSettings(),
    planner: defaultPlannerSettings(),
    notices: defaultNoticesSettings(),
    agents: defaultAgentsSettings(),
  };
}
