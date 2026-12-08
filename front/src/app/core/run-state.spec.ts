import { signal } from '@angular/core';
import { TestBed } from '@angular/core/testing';
import { RunState } from './run-state';

describe('RunState', () => {
  it('follows the page that is migrating and forgets it when it leaves', () => {
    const state = TestBed.inject(RunState);
    expect(state.busy()).toBe(false);
    expect(state.loadSample()).toBe(false);

    const busy = signal(true);
    const loadSample = vi.fn(() => true);
    const detach = state.attach(busy, loadSample);
    expect(state.busy()).toBe(true);
    busy.set(false);
    expect(state.busy()).toBe(false);
    expect(state.loadSample()).toBe(true);

    const other = signal(true);
    const detachOther = state.attach(other);
    detach();
    expect(state.busy()).toBe(true);
    expect(state.loadSample()).toBe(false);
    detachOther();
    expect(state.busy()).toBe(false);
  });

  it('says whether there are samples to load', () => {
    const state = TestBed.inject(RunState);
    expect(state.canSample()).toBe(false);
    const ready = signal(false);
    const detach = state.attach(signal(false), () => true, ready);
    expect(state.canSample()).toBe(false);
    ready.set(true);
    expect(state.canSample()).toBe(true);
    detach();
    expect(state.canSample()).toBe(false);
    const detachDefault = state.attach(signal(false), () => true);
    expect(state.canSample()).toBe(true);
    detachDefault();
  });
});
