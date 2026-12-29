import { useEffect, useState } from "react";
import { invokeCommand } from "../../../shared/tauri/invoke-command";

export interface TaskbarTransparencyStatus {
  enabled: boolean;
  active: boolean;
  mode: string;
  message: string;
  xamlTaskbar: boolean;
}

export function useTaskbarStatus(enabled: boolean, savedTrigger: boolean): TaskbarTransparencyStatus | null {
  const [status, setStatus] = useState<TaskbarTransparencyStatus | null>(null);

  useEffect(() => {
    let active = true;
    void invokeCommand<TaskbarTransparencyStatus>("taskbar_status").then((next) => {
      if (active && next) {
        setStatus(next);
      }
    });
    return () => {
      active = false;
    };
  }, [enabled, savedTrigger]);

  return status;
}
