export interface Shortcut {
  label: string;
  keys: string;
}

interface PlatformHints {
  platform?: string;
  userAgent?: string;
  userAgentData?: { platform?: string };
}

export function isApplePlatform(hints: PlatformHints = navigator): boolean {
  return /mac|iphone|ipad|ipod/i.test(hints.userAgentData?.platform || hints.platform || hints.userAgent || '');
}

export function submitShortcut(apple = isApplePlatform()): Shortcut {
  return apple ? { label: '⌘ + Enter', keys: 'Meta+Enter' } : { label: 'Ctrl + Enter', keys: 'Control+Enter' };
}

export function isSubmitShortcut(event: KeyboardEvent): boolean {
  return !event.defaultPrevented && event.key === 'Enter' && (event.ctrlKey || event.metaKey);
}
