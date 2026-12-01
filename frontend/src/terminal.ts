import type { RegisterTerminalPayload } from './types';

const KEY_STORAGE = 'pases.terminal.key';

function randomKey(): string {
  if (typeof crypto !== 'undefined' && typeof crypto.randomUUID === 'function') {
    return crypto.randomUUID();
  }
  const bytes = new Uint8Array(16);
  if (typeof crypto !== 'undefined' && typeof crypto.getRandomValues === 'function') {
    crypto.getRandomValues(bytes);
  } else {
    for (let index = 0; index < bytes.length; index += 1) {
      bytes[index] = Math.floor(Math.random() * 256);
    }
  }
  return Array.from(bytes, (byte) => byte.toString(16).padStart(2, '0')).join('');
}

export function getTerminalKey(): string {
  let key = localStorage.getItem(KEY_STORAGE);
  if (!key) {
    key = randomKey();
    localStorage.setItem(KEY_STORAGE, key);
  }
  return key;
}

function detectBrowser(userAgent: string): string {
  if (userAgent.includes('Edg/')) return 'Edge';
  if (userAgent.includes('OPR/')) return 'Opera';
  if (userAgent.includes('Firefox/')) return 'Firefox';
  if (userAgent.includes('Chrome/')) return 'Chrome';
  if (userAgent.includes('Safari/')) return 'Safari';
  return 'Navegador';
}

function detectPlatform(): string {
  const navigatorWithData = navigator as Navigator & {
    userAgentData?: { platform?: string };
  };
  const raw = navigatorWithData.userAgentData?.platform || navigator.platform || '';
  if (/win/i.test(raw)) return 'Windows';
  if (/mac/i.test(raw)) return 'macOS';
  if (/android/i.test(raw)) return 'Android';
  if (/iphone|ipad|ipod/i.test(raw)) return 'iOS';
  if (/linux/i.test(raw)) return 'Linux';
  return raw || 'Desconocido';
}

export function collectTerminalInfo(): RegisterTerminalPayload {
  const navigatorWithMemory = navigator as Navigator & { deviceMemory?: number };
  const platform = detectPlatform();
  const browser = detectBrowser(navigator.userAgent);
  const cores =
    typeof navigator.hardwareConcurrency === 'number' ? navigator.hardwareConcurrency : null;

  return {
    key: getTerminalKey(),
    name: `${platform} · ${browser}`,
    platform,
    browser,
    user_agent: navigator.userAgent,
    screen: `${window.screen.width}×${window.screen.height} @${window.devicePixelRatio || 1}x`,
    language: navigator.language || '',
    timezone: Intl.DateTimeFormat().resolvedOptions().timeZone || '',
    cpu_cores: cores,
    memory_gb:
      typeof navigatorWithMemory.deviceMemory === 'number'
        ? navigatorWithMemory.deviceMemory
        : null,
  };
}
