import { isApplePlatform, isSubmitShortcut, submitShortcut } from './shortcut';

describe('shortcut', () => {
  it('recognizes Apple platforms from the most precise hint available', () => {
    expect(isApplePlatform({ userAgentData: { platform: 'macOS' }, platform: 'Win32' })).toBe(true);
    expect(isApplePlatform({ platform: 'MacIntel' })).toBe(true);
    expect(isApplePlatform({ userAgent: 'Mozilla/5.0 (iPad; CPU OS 17_0 like Mac OS X)' })).toBe(true);
    expect(isApplePlatform({ userAgentData: { platform: 'Windows' } })).toBe(false);
    expect(isApplePlatform({ platform: 'Linux x86_64' })).toBe(false);
    expect(isApplePlatform({})).toBe(false);
  });

  it('names the submit shortcut for each platform', () => {
    expect(submitShortcut(true)).toEqual({ label: '⌘ + Enter', keys: 'Meta+Enter' });
    expect(submitShortcut(false)).toEqual({ label: 'Ctrl + Enter', keys: 'Control+Enter' });
  });

  it('accepts Enter with Ctrl or ⌘ unless someone already handled it', () => {
    expect(isSubmitShortcut(new KeyboardEvent('keydown', { key: 'Enter', ctrlKey: true }))).toBe(true);
    expect(isSubmitShortcut(new KeyboardEvent('keydown', { key: 'Enter', metaKey: true }))).toBe(true);
    expect(isSubmitShortcut(new KeyboardEvent('keydown', { key: 'Enter' }))).toBe(false);
    expect(isSubmitShortcut(new KeyboardEvent('keydown', { key: 'a', ctrlKey: true }))).toBe(false);
    const handled = new KeyboardEvent('keydown', { key: 'Enter', ctrlKey: true, cancelable: true });
    handled.preventDefault();
    expect(isSubmitShortcut(handled)).toBe(false);
  });
});
