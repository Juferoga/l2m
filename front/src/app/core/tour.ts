import { MediaMatcher } from '@angular/cdk/layout';
import {
  type ConnectedPosition,
  type OverlayRef,
  type PositionStrategy,
  createFlexibleConnectedPositionStrategy,
  createGlobalPositionStrategy,
  createOverlayRef,
  createRepositionScrollStrategy,
} from '@angular/cdk/overlay';
import { ComponentPortal } from '@angular/cdk/portal';
import { DOCUMENT } from '@angular/common';
import { ApplicationRef, type ComponentRef, Injectable, Injector, computed, inject, signal } from '@angular/core';
import { MatDialog } from '@angular/material/dialog';
import { NavigationEnd, NavigationStart, Router } from '@angular/router';
import { type Subscription, animationFrameScheduler, auditTime, filter, fromEvent, merge } from 'rxjs';
import { TourPopover } from '../shared/tour-popover';
import { Analytics, HELP_SCREENS, type HelpScreen } from './analytics';
import { API, Api } from './api';
import { Auth, JOURNEY_STORAGE_PREFIX, shortHash } from './auth';
import type { JourneyAction, JourneyEvent, JourneyEvents, JourneyStatus, Role } from './models';
import { RunState } from './run-state';
import { beacon, pageName } from './telemetry';

export const TOUR_KEY = 'principal';
export const TOUR_VERSION = 1;
export const TOUR_DELAY_MS = 600;
export const TOUR_FLUSH_MS = 4000;
export const TOUR_BATCH_SIZE = 20;
export const TOUR_COMPACT_QUERY = '(max-width: 900px)';
export const TOUR_DOCK_QUERY = '(max-width: 599.98px)';
export const TOUR_TARGET_CLASS = 'mg-tour-target';
export const TOUR_VEIL_CLASS = 'mg-tour-veil';
export const TOUR_HOLE_PADDING = 12;
export const TOUR_SAMPLE_LABEL = 'Cargar un ejemplo';

export type TourMode = 'first' | 'replay' | 'screen';
export type TourPlacement = 'below' | 'right' | 'above';

export interface TourStep {
  title: string;
  text: string;
  iconText?: string;
  anchor?: string;
  route?: string;
  placement?: TourPlacement;
  action?: 'sample';
  roles?: readonly Role[];
}

const BELOW: ConnectedPosition = { originX: 'start', originY: 'bottom', overlayX: 'start', overlayY: 'top', offsetY: 12 };
const BELOW_END: ConnectedPosition = { originX: 'end', originY: 'bottom', overlayX: 'end', overlayY: 'top', offsetY: 12 };
const ABOVE: ConnectedPosition = { originX: 'start', originY: 'top', overlayX: 'start', overlayY: 'bottom', offsetY: -12 };
const ABOVE_CENTER: ConnectedPosition = { originX: 'center', originY: 'top', overlayX: 'center', overlayY: 'bottom', offsetY: -12 };
const RIGHT: ConnectedPosition = { originX: 'end', originY: 'center', overlayX: 'start', overlayY: 'center', offsetX: 12 };
const LEFT: ConnectedPosition = { originX: 'start', originY: 'center', overlayX: 'end', overlayY: 'center', offsetX: -12 };

const HOLE_EDGES = ['top', 'right', 'bottom', 'left'] as const;

const POSITIONS: Readonly<Record<TourPlacement, ConnectedPosition[]>> = {
  below: [BELOW, BELOW_END, ABOVE, RIGHT, LEFT],
  right: [RIGHT, BELOW, ABOVE],
  above: [ABOVE_CENTER],
};

const HISTORY_STEP: TourStep = {
  anchor: 'historial',
  placement: 'right',
  title: 'Historial',
  text: 'Aquí quedan las migraciones, con su reporte y el código generado.',
  iconText: 'El icono de Historial guarda las migraciones, con su reporte y el código.',
};

const HELP_STEP: TourStep = {
  anchor: 'ayuda',
  placement: 'right',
  title: 'Cuando quieras repasar',
  text: 'Desde este botón de ayuda vuelves a ver el recorrido.',
};

const MIGRATOR_STEPS: readonly TourStep[] = [
  { title: 'Te damos la bienvenida', text: 'En un minuto te mostramos dónde está cada cosa. Puedes saltarlo cuando quieras.' },
  { anchor: 'modo', route: '/migrar', title: 'Archivo o proyecto', text: 'Migra un archivo suelto o cambia a Proyecto para subir un .zip.' },
  { anchor: 'ejemplos', route: '/migrar', action: 'sample', title: 'Ejemplos', text: '¿Sin código a mano? Carga un ejemplo y pruébalo de una vez.' },
  { anchor: 'origen', route: '/migrar', title: 'Origen y destino', text: 'Elige el lenguaje de tu código y el lenguaje al que lo quieres llevar.' },
  { anchor: 'migrar', route: '/migrar', title: 'Migrar', text: 'Se activa cuando hay código. Púlsalo o usa Ctrl/⌘ + Enter.' },
  HISTORY_STEP,
  HELP_STEP,
];

const AUDITOR_STEPS: readonly TourStep[] = [
  { title: 'Te damos la bienvenida', text: 'Tu rol es de consulta. Te mostramos dónde revisar lo que se ha migrado.' },
  HISTORY_STEP,
  {
    anchor: 'reglas',
    placement: 'right',
    title: 'Reglas',
    text: 'Qué traduce el motor y qué advierte, con ejemplos.',
    iconText: 'El icono de Reglas muestra qué traduce el motor y qué advierte.',
  },
  {
    anchor: 'metricas',
    placement: 'right',
    title: 'Métricas',
    text: 'Uso, tiempos y resultados de todas las migraciones.',
    iconText: 'El icono de Métricas resume uso, tiempos y resultados.',
  },
  HELP_STEP,
];

export const TOUR_STEPS: Readonly<Record<Role, readonly TourStep[]>> = {
  admin: MIGRATOR_STEPS,
  migrador: MIGRATOR_STEPS,
  auditor: AUDITOR_STEPS,
};

const MIGRATORS: readonly Role[] = ['admin', 'migrador'];

const STATUS_STEP: TourStep = { anchor: 'estado', title: 'Filtra por estado', text: 'Deja solo lo que terminó, falló o sigue en curso.' };

export const SCREEN_TOURS: Readonly<Partial<Record<HelpScreen, readonly TourStep[]>>> = {
  historial: [
    { anchor: 'tipo', title: 'Archivos o proyectos', text: 'Pasa del historial de archivos sueltos al de proyectos.' },
    { anchor: 'alcance', title: 'Mías o todas', text: 'Cambia entre lo que migraste tú y lo de todo el equipo.' },
    STATUS_STEP,
    { anchor: 'fila', title: 'Abre una migración', text: 'Pulsa el id para ver el código generado y el reporte.' },
  ],
  'historial-proyectos': [
    { anchor: 'tipo', title: 'Archivos o proyectos', text: 'Vuelve al historial de archivos sueltos desde aquí.' },
    { anchor: 'alcance', title: 'Míos o todos', text: 'Cambia entre los proyectos que subiste tú y los de todo el equipo.' },
    STATUS_STEP,
    { anchor: 'fila', title: 'Abre un proyecto', text: 'Pulsa el id para ver sus archivos, el reporte y descargarlo.' },
  ],
  detalle: [
    { anchor: 'resultado', title: 'Código generado', text: 'Cópialo o descárgalo desde estos botones.' },
    { anchor: 'reporte', title: 'Reporte', text: 'Pulsa una línea del reporte y te llevamos a ella en el código.' },
    { anchor: 'fases', title: 'Estado y tiempos', text: 'Cuánto tardó cada fase o si salió de la caché.' },
  ],
  proyecto: [
    { anchor: 'remigrar', roles: MIGRATORS, title: 'Otro destino', text: 'Migra el mismo proyecto a otro lenguaje sin volver a subirlo.' },
    { anchor: 'descargar', title: 'Descarga', text: 'Baja el proyecto migrado en un .zip cuando termina.' },
    { anchor: 'pestanas', title: 'Archivos y reporte', text: 'Revisa cada archivo, sus advertencias y el grafo de dependencias.' },
  ],
  reglas: [
    { anchor: 'lenguaje', title: 'Lenguaje de origen', text: 'Muestra solo las reglas de un lenguaje.' },
    { anchor: 'lista', placement: 'right', title: 'Reglas', text: 'Elige una para ver qué traduce y qué advierte.' },
    { anchor: 'ejemplo', title: 'Ejemplo', text: 'El código de entrada y lo que sale en cada destino.' },
  ],
  metricas: [
    { anchor: 'totales', title: 'Totales', text: 'Cuántas migraciones hubo, cuántas fallaron y cuánto tardan.' },
    { anchor: 'grafana', title: 'Servicios', text: 'El detalle técnico de cada servicio se abre en Grafana.' },
  ],
  usuarios: [
    { anchor: 'buscar', roles: ['admin'], title: 'Busca a alguien', text: 'Filtra la lista por nombre o por correo.' },
    { anchor: 'resumen', roles: ['admin'], title: 'Recorrido guiado', text: 'Quién lo terminó o lo saltó, siempre en cifras.' },
    { anchor: 'usuarios', roles: ['admin'], title: 'Usuarios', text: 'Actividad, rol y estado del recorrido de cada persona.' },
  ],
};

export function tourStorageKey(user: string): string {
  return `${JOURNEY_STORAGE_PREFIX}${TOUR_KEY}.${shortHash(user)}`;
}

export function storedTourVersion(user: string): number {
  try {
    const version = Number(localStorage.getItem(tourStorageKey(user))?.split(':')[0]);
    return Number.isInteger(version) ? version : 0;
  } catch {
    return 0;
  }
}

function editing(element: Element | null): boolean {
  return element instanceof HTMLInputElement || element instanceof HTMLTextAreaElement || element instanceof HTMLSelectElement || (element instanceof HTMLElement && element.isContentEditable);
}

function lastStatus(events: readonly JourneyEvent[]): JourneyStatus | null {
  const last = [...events].reverse().find((event) => event.action === 'started' || event.action === 'completed' || event.action === 'skipped');
  return last ? (last.action as JourneyStatus) : null;
}

@Injectable({ providedIn: 'root' })
export class Tour {
  private readonly api = inject(Api);
  private readonly auth = inject(Auth);
  private readonly router = inject(Router);
  private readonly appRef = inject(ApplicationRef);
  private readonly injector = inject(Injector);
  private readonly dialog = inject(MatDialog);
  private readonly run = inject(RunState);
  private readonly analytics = inject(Analytics);
  private readonly media = inject(MediaMatcher);
  private readonly document = inject(DOCUMENT);
  private readonly buffer: JourneyEvent[] = [];
  private overlay: OverlayRef | null = null;
  private popover: ComponentRef<TourPopover> | null = null;
  private watchers: Subscription | null = null;
  private target: HTMLElement | null = null;
  private returnFocus: HTMLElement | null = null;
  private flushTimer: ReturnType<typeof setTimeout> | undefined;
  private startTimer: ReturnType<typeof setTimeout> | undefined;
  private schedules = 0;
  private moves = 0;
  private reached = 0;
  private moving = false;
  private readonly list = signal<readonly TourStep[]>([]);

  readonly mode = signal<TourMode | null>(null);
  readonly index = signal(0);
  readonly active = computed(() => this.mode() !== null);
  readonly steps = this.list.asReadonly();

  get pending(): readonly JourneyEvent[] {
    return this.buffer;
  }

  arm(): () => void {
    const navigation = this.router.events.pipe(filter((event) => event instanceof NavigationStart || event instanceof NavigationEnd)).subscribe((event) => {
      if (event instanceof NavigationStart) this.onLeave();
      else if (!this.active()) this.schedule();
    });
    const onHidden = () => {
      if (this.document.visibilityState === 'hidden') this.leave();
    };
    const onPageHide = () => this.leave();
    this.document.addEventListener('visibilitychange', onHidden);
    addEventListener('pagehide', onPageHide);
    this.schedule();
    return () => {
      navigation.unsubscribe();
      this.document.removeEventListener('visibilitychange', onHidden);
      removeEventListener('pagehide', onPageHide);
      this.schedules++;
      clearTimeout(this.startTimer);
      this.close();
      this.flush();
    };
  }

  seen(): boolean {
    const profile = this.auth.profile();
    if (!profile) return false;
    return (profile.journeys?.tour?.version ?? 0) >= TOUR_VERSION || storedTourVersion(profile.user) >= TOUR_VERSION;
  }

  canAutoStart(): boolean {
    return (
      !this.active() &&
      this.auth.profile() !== null &&
      !this.seen() &&
      this.router.url.split(/[?#]/)[0] === this.auth.home() &&
      !this.run.busy() &&
      !editing(this.document.activeElement) &&
      this.dialog.openDialogs.length === 0 &&
      !this.media.matchMedia(TOUR_COMPACT_QUERY).matches
    );
  }

  replay(): void {
    if (this.active()) {
      this.popover?.instance.focus();
      return;
    }
    void this.start(this.seen() ? 'replay' : 'first');
  }

  help(): void {
    if (this.active()) {
      this.popover?.instance.focus();
      return;
    }
    const screen = pageName(this.router.url);
    if ((HELP_SCREENS as readonly string[]).includes(screen)) this.analytics.event(`ayuda/${screen as HelpScreen}`);
    const steps = this.screenSteps(screen);
    if (steps.length) void this.open('screen', steps);
    else this.replay();
  }

  screenSteps(screen: string): readonly TourStep[] {
    const role = this.auth.role();
    return (SCREEN_TOURS[screen as HelpScreen] ?? []).filter(
      (step) => (!step.roles || (role !== null && step.roles.includes(role))) && (!step.anchor || this.anchor(step.anchor) !== null),
    );
  }

  start(mode: Exclude<TourMode, 'screen'>): Promise<void> {
    return this.open(mode, TOUR_STEPS[this.auth.role() ?? 'migrador']);
  }

  private async open(mode: TourMode, steps: readonly TourStep[]): Promise<void> {
    if (this.active()) return;
    this.list.set(steps);
    this.mode.set(mode);
    this.reached = 0;
    this.returnFocus = this.document.activeElement instanceof HTMLElement ? this.document.activeElement : null;
    this.record(0, mode === 'first' ? 'started' : 'replayed');
    if (mode === 'first') this.auth.markJourney({ key: TOUR_KEY, version: TOUR_VERSION, status: 'started', step: 0 });
    await this.show(0);
  }

  next(): Promise<void> {
    const index = this.index();
    if (index >= this.steps().length - 1) {
      this.finish('completed');
      return Promise.resolve();
    }
    return this.show(index + 1);
  }

  back(): Promise<void> {
    return this.index() > 0 ? this.show(this.index() - 1) : Promise.resolve();
  }

  skip(): void {
    this.finish('skipped');
  }

  act(): Promise<void> {
    if (this.steps()[this.index()]?.action === 'sample') this.run.loadSample();
    return this.next();
  }

  flush(): void {
    clearTimeout(this.flushTimer);
    this.flushTimer = undefined;
    const user = this.auth.profile()?.user;
    while (this.buffer.length) {
      const events = this.buffer.splice(0, TOUR_BATCH_SIZE);
      const state = lastStatus(events);
      const keep = (value: string | null) => {
        if (user && state) this.store(user, value);
      };
      this.api.tourEvents(TOUR_KEY, this.batch(events)).subscribe({
        next: () => keep(null),
        error: () => keep(`${TOUR_VERSION}:${state}`),
      });
    }
  }

  private leave(): void {
    clearTimeout(this.flushTimer);
    this.flushTimer = undefined;
    while (this.buffer.length) beacon(`${API.journeys}/tour/${TOUR_KEY}/events`, JSON.stringify(this.batch(this.buffer.splice(0, TOUR_BATCH_SIZE))));
  }

  private store(user: string, value: string | null): void {
    try {
      if (value) localStorage.setItem(tourStorageKey(user), value);
      else localStorage.removeItem(tourStorageKey(user));
    } catch {
      return;
    }
  }

  private schedule(): void {
    const ticket = ++this.schedules;
    clearTimeout(this.startTimer);
    if (!this.canAutoStart()) return;
    void this.appRef.whenStable().then(() => {
      if (ticket !== this.schedules) return;
      this.startTimer = setTimeout(() => {
        if (ticket === this.schedules && this.canAutoStart()) void this.start('first');
      }, TOUR_DELAY_MS);
    });
  }

  private onLeave(): void {
    if (this.active() && !this.moving) this.skip();
  }

  private async show(index: number): Promise<void> {
    const step = this.steps()[index];
    const ticket = ++this.moves;
    this.unmark();
    if (step.route && this.router.url.split(/[?#]/)[0] !== step.route) {
      this.moving = true;
      try {
        await this.router.navigateByUrl(step.route);
        await this.appRef.whenStable();
      } finally {
        this.moving = false;
      }
    }
    if (!this.active() || ticket !== this.moves) return;
    this.index.set(index);
    if (index > this.reached) {
      this.reached = index;
      this.record(index, 'step');
    }
    const target = step.anchor ? this.anchor(step.anchor) : null;
    this.render(step, index, target);
  }

  private render(step: TourStep, index: number, target: HTMLElement | null): void {
    if (target) {
      target.scrollIntoView?.({ block: 'nearest', behavior: this.reducedMotion() ? 'auto' : 'smooth' });
      target.classList.add(TOUR_TARGET_CLASS);
      this.target = target;
    }
    const docked = target !== null && this.docked(target);
    const strategy = target
      ? createFlexibleConnectedPositionStrategy(this.injector, target)
          .withPositions(POSITIONS[docked ? 'above' : (step.placement ?? 'below')])
          .withFlexibleDimensions(!docked)
          .withPush(true)
          .withViewportMargin(12)
      : createGlobalPositionStrategy(this.injector).centerHorizontally().centerVertically();
    const popover = this.attach(strategy);
    popover.setInput('heading', step.title);
    popover.setInput('text', target && step.iconText && this.iconsOnly(target) ? step.iconText : step.text);
    popover.setInput('position', index);
    popover.setInput('total', this.steps().length);
    popover.setInput('centered', !target);
    popover.setInput('action', step.action === 'sample' && this.run.canSample() ? TOUR_SAMPLE_LABEL : null);
    popover.changeDetectorRef.detectChanges();
    this.overlay?.updatePosition();
    this.place();
    popover.instance.focus();
  }

  private place(): void {
    const veil = this.overlay?.backdropElement;
    if (!veil) return;
    const rect = this.target?.getBoundingClientRect();
    const edges = rect && {
      top: rect.top - TOUR_HOLE_PADDING,
      right: rect.right + TOUR_HOLE_PADDING,
      bottom: rect.bottom + TOUR_HOLE_PADDING,
      left: rect.left - TOUR_HOLE_PADDING,
    };
    for (const edge of HOLE_EDGES) {
      if (edges) veil.style.setProperty(`--mg-tour-${edge}`, `${edges[edge]}px`);
      else veil.style.removeProperty(`--mg-tour-${edge}`);
    }
  }

  private anchor(name: string): HTMLElement | null {
    return this.document.querySelector<HTMLElement>(`[data-tour="${name}"]`);
  }

  private iconsOnly(target: HTMLElement): boolean {
    return target.closest('.collapsed') !== null || (this.media.matchMedia(TOUR_COMPACT_QUERY).matches && !this.media.matchMedia(TOUR_DOCK_QUERY).matches);
  }

  private docked(target: HTMLElement): boolean {
    return this.media.matchMedia(TOUR_DOCK_QUERY).matches && target.closest('.side nav') !== null;
  }

  private attach(strategy: PositionStrategy): ComponentRef<TourPopover> {
    if (this.overlay && this.popover) {
      this.overlay.updatePositionStrategy(strategy);
      return this.popover;
    }
    const overlay = createOverlayRef(this.injector, {
      positionStrategy: strategy,
      scrollStrategy: createRepositionScrollStrategy(this.injector),
      panelClass: 'mg-tour-panel',
      hasBackdrop: true,
      backdropClass: TOUR_VEIL_CLASS,
    });
    const popover = overlay.attach(new ComponentPortal(TourPopover));
    popover.instance.next.subscribe(() => void this.next());
    popover.instance.back.subscribe(() => void this.back());
    popover.instance.act.subscribe(() => void this.act());
    popover.instance.skip.subscribe(() => this.skip());
    this.watchers = overlay.keydownEvents().subscribe((event) => {
      if (event.key !== 'Escape') return;
      event.preventDefault();
      this.skip();
    });
    this.watchers.add(
      merge(fromEvent(this.document, 'scroll', { capture: true, passive: true }), fromEvent(window, 'resize', { passive: true }))
        .pipe(auditTime(0, animationFrameScheduler))
        .subscribe(() => this.place()),
    );
    this.overlay = overlay;
    this.popover = popover;
    return popover;
  }

  private finish(status: 'completed' | 'skipped'): void {
    if (!this.active()) return;
    if (this.mode() === 'first') {
      this.record(this.index(), status);
      this.auth.markJourney({ key: TOUR_KEY, version: TOUR_VERSION, status, step: Math.max(this.reached, this.index()) });
    }
    this.close();
    this.flush();
  }

  private close(): void {
    const wasActive = this.active();
    this.moves++;
    this.mode.set(null);
    this.unmark();
    this.watchers?.unsubscribe();
    this.watchers = null;
    this.overlay?.dispose();
    this.overlay = null;
    this.popover = null;
    if (wasActive && this.returnFocus?.isConnected) this.returnFocus.focus();
    this.returnFocus = null;
  }

  private unmark(): void {
    this.target?.classList.remove(TOUR_TARGET_CLASS);
    this.target = null;
    this.place();
  }

  private reducedMotion(): boolean {
    return this.media.matchMedia('(prefers-reduced-motion: reduce)').matches;
  }

  private batch(events: JourneyEvent[]): JourneyEvents {
    return this.measured() ? { version: TOUR_VERSION, events } : { version: TOUR_VERSION, events, measure: false };
  }

  private measured(): boolean {
    return !this.analytics.optOut() && this.analytics.browser === null;
  }

  private record(step: number, action: JourneyAction): void {
    if (this.mode() === 'screen' || (!this.measured() && (action === 'step' || action === 'replayed'))) return;
    this.buffer.push({ step, action });
    this.flushTimer ??= setTimeout(() => this.flush(), TOUR_FLUSH_MS);
  }
}
