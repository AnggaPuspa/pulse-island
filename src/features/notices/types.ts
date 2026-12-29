export type NoticeKind = "call" | "message" | "general";

export interface NoticeItem {
  id: string;
  windowsId?: number;
  appId: string;
  appName: string;
  iconPng?: string;
  title: string;
  body: string;
  receivedAt: number;
  read: boolean;
  otp?: string;
  source: "windows" | "agent" | "planner" | "timer";
  kind?: NoticeKind;
  missed?: boolean;
}

export interface LiveCallSnapshot {
  active: boolean;
  appName: string;
  appKey: string;
  startedAtMs: number;
  isCallApp: boolean;
}

export interface NoticeAccessInfo {
  status: "allowed" | "denied" | "unspecified" | "unavailable";
  livePush: boolean;
  mode: "push" | "on-open";
  reason?: string;
}

export interface NoticesSnapshot {
  items: NoticeItem[];
  unreadCount: number;
  access: NoticeAccessInfo;
}

export function emptyNoticesSnapshot(): NoticesSnapshot {
  return {
    items: [],
    unreadCount: 0,
    access: { status: "unspecified", livePush: false, mode: "on-open" },
  };
}

export function emptyLiveCall(): LiveCallSnapshot {
  return {
    active: false,
    appName: "",
    appKey: "",
    startedAtMs: 0,
    isCallApp: false,
  };
}
