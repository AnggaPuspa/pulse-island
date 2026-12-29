import {
  Activity,
  AlertCircle,
  AlertTriangle,
  Archive,
  BarChart2,
  Battery,
  BatteryCharging,
  Bell,
  BookmarkPlus,
  Bot,
  Calendar,
  Check,
  CheckCircle2,
  ChevronDown,
  ChevronLeft,
  ChevronRight,
  Clipboard,
  Clock,
  Copy,
  Cpu,
  ExternalLink,
  File,
  FileText,
  HardDrive,
  House,
  Image,
  Mic,
  Music,
  NotebookPen,
  Pause,
  Phone,
  PhoneIncoming,
  PhoneOff,
  Play,
  Plus,
  RotateCcw,
  Search,
  Settings,
  SkipBack,
  SkipForward,
  Thermometer,
  Timer,
  Trash2,
  X,
  type LucideIcon,
} from "lucide-react";

const ICON_MAP = {
  house: House,
  bot: Bot,
  music: Music,
  "notebook-pen": NotebookPen,
  clipboard: Clipboard,
  timer: Timer,
  archive: Archive,
  "bar-chart-2": BarChart2,
  activity: Activity,
  settings: Settings,
  cpu: Cpu,
  "hard-drive": HardDrive,
  battery: Battery,
  "battery-charging": BatteryCharging,
  bell: Bell,
  calendar: Calendar,
  thermometer: Thermometer,
  "chevron-down": ChevronDown,
  "chevron-left": ChevronLeft,
  "chevron-right": ChevronRight,
  plus: Plus,
  x: X,
  play: Play,
  pause: Pause,
  "skip-back": SkipBack,
  "skip-forward": SkipForward,
  check: Check,
  "check-circle": CheckCircle2,
  "alert-circle": AlertCircle,
  "alert-triangle": AlertTriangle,
  clock: Clock,
  search: Search,
  copy: Copy,
  bookmark: BookmarkPlus,
  trash: Trash2,
  "external-link": ExternalLink,
  "rotate-ccw": RotateCcw,
  file: File,
  "file-text": FileText,
  image: Image,
  mic: Mic,
  phone: Phone,
  "phone-incoming": PhoneIncoming,
  "phone-off": PhoneOff,
} satisfies Record<string, LucideIcon>;

export type AppIconName = keyof typeof ICON_MAP;

export type AppIconSize = 14 | 16 | 18 | 20;

interface AppIconProps {
  name: AppIconName;
  size?: AppIconSize;
  className?: string;
}

const STROKE_WIDTH = 1.75;

export function AppIcon({ name, size = 16, className }: AppIconProps) {
  const Icon = ICON_MAP[name];
  return <Icon size={size} strokeWidth={STROKE_WIDTH} className={className} aria-hidden="true" />;
}
