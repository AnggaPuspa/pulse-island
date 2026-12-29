export function playTimerSound(): void {
  try {
    const context = new AudioContext();
    void context.resume().catch(() => {});
    const now = context.currentTime;
    playTone(context, 880, now, 0.16, 0.16);
    playTone(context, 1175, now + 0.18, 0.22, 0.16);
    window.setTimeout(() => {
      void context.close().catch(() => {});
    }, 600);
  } catch {
    // Native chime handles fallback when AudioContext is unavailable.
  }
}

function playTone(
  context: AudioContext,
  freq: number,
  startAt: number,
  duration: number,
  volume: number,
): void {
  const osc = context.createOscillator();
  const gain = context.createGain();
  osc.type = "sine";
  osc.frequency.setValueAtTime(freq, startAt);
  gain.gain.setValueAtTime(volume, startAt);
  gain.gain.exponentialRampToValueAtTime(0.001, startAt + duration);
  osc.connect(gain);
  gain.connect(context.destination);
  osc.start(startAt);
  osc.stop(startAt + duration);
}
