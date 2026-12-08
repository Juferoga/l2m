import { TestBed } from '@angular/core/testing';
import { type Event, NavigationCancel, NavigationCancellationCode, NavigationEnd, NavigationError, NavigationStart, Router } from '@angular/router';
import { Subject, of, switchMap, throwError } from 'rxjs';
import { COVER_DELAY_MS, LOADING_DELAY_MS, LOADING_MIN_VISIBLE_MS, Loading } from './loading';
import { backoffDelay, pollJob } from './polling';
import { makeProject } from './testing';

describe('Loading', () => {
  let events: Subject<Event>;
  let loading: Loading;

  beforeEach(() => {
    vi.useFakeTimers();
    events = new Subject<Event>();
    TestBed.configureTestingModule({ providers: [{ provide: Router, useValue: { events } }] });
    loading = TestBed.inject(Loading);
  });

  afterEach(() => vi.useRealTimers());

  it('stays hidden when the load ends before the delay', () => {
    const end = loading.begin();
    vi.advanceTimersByTime(LOADING_DELAY_MS - 1);
    end();
    vi.advanceTimersByTime(LOADING_DELAY_MS * 4);
    expect(loading.visible()).toBe(false);
  });

  it('appears on long loads and leaves once they end, after a short minimum', () => {
    const end = loading.begin();
    vi.advanceTimersByTime(LOADING_DELAY_MS - 1);
    expect(loading.visible()).toBe(false);
    vi.advanceTimersByTime(1);
    expect(loading.visible()).toBe(true);

    vi.advanceTimersByTime(100);
    end();
    expect(loading.visible()).toBe(true);
    vi.advanceTimersByTime(LOADING_MIN_VISIBLE_MS - 100);
    expect(loading.visible()).toBe(false);
  });

  it('leaves at once when it has been visible long enough', () => {
    const end = loading.begin();
    vi.advanceTimersByTime(LOADING_DELAY_MS + LOADING_MIN_VISIBLE_MS);
    end();
    vi.advanceTimersByTime(0);
    expect(loading.visible()).toBe(false);
  });

  it('waits for every concurrent load and ignores repeated ends', () => {
    const first = loading.begin();
    vi.advanceTimersByTime(200);
    const second = loading.begin();
    vi.advanceTimersByTime(200);
    expect(loading.visible()).toBe(true);

    first();
    first();
    vi.advanceTimersByTime(LOADING_MIN_VISIBLE_MS * 2);
    expect(loading.visible()).toBe(true);
    second();
    vi.advanceTimersByTime(LOADING_MIN_VISIBLE_MS);
    expect(loading.visible()).toBe(false);
  });

  it('stays up when a new load starts while it is about to leave', () => {
    const first = loading.begin();
    vi.advanceTimersByTime(LOADING_DELAY_MS);
    first();
    const second = loading.begin();
    vi.advanceTimersByTime(LOADING_MIN_VISIBLE_MS * 2);
    expect(loading.visible()).toBe(true);
    second();
    vi.advanceTimersByTime(LOADING_MIN_VISIBLE_MS);
    expect(loading.visible()).toBe(false);
  });

  it('tracks an observable until it completes or fails', () => {
    const pending = new Subject<string>();
    const values: string[] = [];
    loading.track(pending).subscribe((value) => values.push(value));
    vi.advanceTimersByTime(LOADING_DELAY_MS);
    expect(loading.visible()).toBe(true);
    pending.next('listo');
    pending.complete();
    vi.advanceTimersByTime(LOADING_MIN_VISIBLE_MS);
    expect(values).toEqual(['listo']);
    expect(loading.visible()).toBe(false);

    loading.track(throwError(() => new Error('boom'))).subscribe({ error: () => undefined });
    vi.advanceTimersByTime(LOADING_DELAY_MS * 2);
    expect(loading.visible()).toBe(false);
  });

  it('starts counting only when the tracked observable is subscribed', () => {
    const tracked = loading.track(new Subject<never>());
    vi.advanceTimersByTime(LOADING_DELAY_MS * 2);
    expect(loading.visible()).toBe(false);
    const subscription = tracked.subscribe();
    vi.advanceTimersByTime(LOADING_DELAY_MS);
    expect(loading.visible()).toBe(true);
    subscription.unsubscribe();
    vi.advanceTimersByTime(LOADING_MIN_VISIBLE_MS);
    expect(loading.visible()).toBe(false);
  });

  it('covers slow navigations and hides once they end', () => {
    events.next(new NavigationStart(1, '/proyectos'));
    vi.advanceTimersByTime(LOADING_DELAY_MS);
    expect(loading.visible()).toBe(true);
    events.next(new NavigationEnd(1, '/proyectos', '/proyectos'));
    vi.advanceTimersByTime(LOADING_MIN_VISIBLE_MS);
    expect(loading.visible()).toBe(false);
  });

  it('ignores quick navigations', () => {
    events.next(new NavigationStart(1, '/historial'));
    vi.advanceTimersByTime(LOADING_DELAY_MS - 1);
    events.next(new NavigationEnd(1, '/historial', '/historial'));
    vi.advanceTimersByTime(LOADING_DELAY_MS);
    expect(loading.visible()).toBe(false);
  });

  it('hides when a navigation is cancelled or fails', () => {
    events.next(new NavigationStart(1, '/admin'));
    vi.advanceTimersByTime(LOADING_DELAY_MS);
    events.next(new NavigationCancel(1, '/admin', 'guard', NavigationCancellationCode.GuardRejected));
    vi.advanceTimersByTime(LOADING_MIN_VISIBLE_MS);
    expect(loading.visible()).toBe(false);

    events.next(new NavigationStart(2, '/proyectos'));
    vi.advanceTimersByTime(LOADING_DELAY_MS);
    events.next(new NavigationError(2, '/proyectos', new Error('chunk')));
    vi.advanceTimersByTime(LOADING_MIN_VISIBLE_MS);
    expect(loading.visible()).toBe(false);
  });

  it('counts a navigation superseded by another only once', () => {
    events.next(new NavigationStart(1, '/proyectos'));
    vi.advanceTimersByTime(200);
    events.next(new NavigationStart(2, '/historial'));
    vi.advanceTimersByTime(200);
    expect(loading.visible()).toBe(true);
    events.next(new NavigationEnd(2, '/historial', '/historial'));
    vi.advanceTimersByTime(LOADING_MIN_VISIBLE_MS);
    expect(loading.visible()).toBe(false);
  });

  it('is never triggered by migration polling', () => {
    const load = vi.fn(() => of(makeProject({}, 'running')));
    const subscription = pollJob(load).subscribe();
    vi.advanceTimersByTime(60_000);
    expect(load).toHaveBeenCalled();
    expect(loading.visible()).toBe(false);
    subscription.unsubscribe();
  });

  it('lets go of a tracked upload as soon as polling takes over', () => {
    const upload = new Subject<ReturnType<typeof makeProject>>();
    const subscription = loading
      .track(upload)
      .pipe(switchMap((created) => pollJob(() => of(makeProject({ id: created.id }, 'running')))))
      .subscribe();
    vi.advanceTimersByTime(LOADING_DELAY_MS);
    expect(loading.visible()).toBe(true);
    upload.next(makeProject({}, 'queued'));
    upload.complete();
    vi.advanceTimersByTime(LOADING_MIN_VISIBLE_MS + backoffDelay(0) * 20);
    expect(loading.visible()).toBe(false);
    subscription.unsubscribe();
  });

  describe('heavy loads', () => {
    it('cover the screen only after the long delay and hide the pill meanwhile', () => {
      const end = loading.begin({ label: 'Subiendo coop.zip…' });
      vi.advanceTimersByTime(LOADING_DELAY_MS);
      expect(loading.visible()).toBe(true);
      expect(loading.cover()).toBeNull();
      vi.advanceTimersByTime(COVER_DELAY_MS - LOADING_DELAY_MS - 1);
      expect(loading.cover()).toBeNull();
      vi.advanceTimersByTime(1);
      expect(loading.cover()?.label).toBe('Subiendo coop.zip…');
      expect(loading.visible()).toBe(false);

      end();
      expect(loading.cover()).toBeNull();
      vi.advanceTimersByTime(LOADING_MIN_VISIBLE_MS);
      expect(loading.visible()).toBe(false);
    });

    it('never cover for ordinary loads', () => {
      const end = loading.begin();
      vi.advanceTimersByTime(COVER_DELAY_MS * 4);
      expect(loading.visible()).toBe(true);
      expect(loading.cover()).toBeNull();
      end();
    });

    it('stay with the pill when they end before the long delay', () => {
      const end = loading.begin({ label: 'Descargando…' });
      vi.advanceTimersByTime(COVER_DELAY_MS - 1);
      end();
      vi.advanceTimersByTime(COVER_DELAY_MS);
      expect(loading.cover()).toBeNull();
    });

    it('go to the background without bringing the pill back', () => {
      const end = loading.begin({ label: 'Migrando…', detachable: true });
      vi.advanceTimersByTime(COVER_DELAY_MS);
      loading.release();
      expect(loading.cover()).toBeNull();
      vi.advanceTimersByTime(LOADING_MIN_VISIBLE_MS);
      expect(loading.visible()).toBe(false);
      vi.advanceTimersByTime(COVER_DELAY_MS * 2);
      expect(loading.cover()).toBeNull();
      end();
      expect(loading.visible()).toBe(false);
    });

    it('keep covering for the loads that cannot go to the background', () => {
      const pinned = loading.begin({ label: 'Remigrando…' });
      const loose = loading.begin({ label: 'Migrando…', detachable: true });
      vi.advanceTimersByTime(COVER_DELAY_MS);
      expect(loading.cover()?.label).toBe('Migrando…');
      loading.release();
      expect(loading.cover()?.label).toBe('Remigrando…');
      loose();
      pinned();
      expect(loading.cover()).toBeNull();
    });

    it('track an observable until it fails or is cancelled', () => {
      const failing = new Subject<never>();
      loading.track(failing, { label: 'Subiendo…' }).subscribe({ error: () => undefined });
      vi.advanceTimersByTime(COVER_DELAY_MS);
      expect(loading.cover()).not.toBeNull();
      failing.error(new Error('boom'));
      expect(loading.cover()).toBeNull();

      const subscription = loading.track(new Subject<never>(), { label: 'Descargando…' }).subscribe();
      vi.advanceTimersByTime(COVER_DELAY_MS);
      expect(loading.cover()).not.toBeNull();
      subscription.unsubscribe();
      expect(loading.cover()).toBeNull();
    });
  });
});
