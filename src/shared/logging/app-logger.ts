export type LogLevel = "info" | "warn" | "error";

export function logAppEvent(level: LogLevel, moduleName: string, message: string): void {
  const line = `[pulse-island] ${moduleName}: ${message}`;
  if (level === "error") {
    console.error(line);
    return;
  }
  if (level === "warn") {
    console.warn(line);
    return;
  }
  console.info(line);
}
