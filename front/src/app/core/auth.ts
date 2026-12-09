import { HttpClient } from '@angular/common/http';
import { DOCUMENT } from '@angular/common';
import { Injectable, type Type, computed, inject, signal } from '@angular/core';
import { catchError, firstValueFrom, of } from 'rxjs';
import { Analytics, ONCE_KEY } from './analytics';
import { API } from './api';
import { devIdentity } from './dev-interceptors';
import { MigrationDraft } from './migration-draft';
import { Telemetry } from './telemetry';
import type { JourneyState, Role, SurveyState } from './models';

export type { Role } from './models';

export interface Me {
  user: string;
  role: Role;
  authenticated: boolean;
  loginRequired?: boolean;
  displayName?: string;
  revealEmails?: boolean;
  journeys?: { tour: JourneyState | null };
  surveys?: { ces: SurveyState };
}

export interface DevIdentity {
  login: Type<unknown> | null;
  forget(): void;
}

export const ROLES: readonly Role[] = ['admin', 'migrador', 'auditor'];

export const ROLE_LABELS: Readonly<Record<Role, string>> = {
  admin: 'Administrador',
  migrador: 'Migrador',
  auditor: 'Auditor (solo lectura)',
};

export const SIGN_OUT_URL = '/oauth2/sign_out?rd=/';
export const JOURNEY_STORAGE_PREFIX = 'mg.tour.';
export const SIGNED_IN_HOME = '/migrar';
export const LOCAL_NAME = 'Modo local';

export function canEnter(me: Me | null | undefined): boolean {
  return me?.authenticated === true || me?.loginRequired === false;
}

export function safeReturn(target: string | undefined): string | null {
  return target?.startsWith('/') && !target.startsWith('//') ? target : null;
}

export function signInUrl(target: string | undefined): string {
  return `/oauth2/start?rd=${encodeURIComponent(safeReturn(target) ?? SIGNED_IN_HOME)}`;
}

export function shortHash(value: string): string {
  let hash = 0x811c9dc5;
  for (let index = 0; index < value.length; index++) {
    hash ^= value.charCodeAt(index);
    hash = Math.imul(hash, 0x01000193);
  }
  return (hash >>> 0).toString(36);
}

export function forgetJourneys(storage: Storage = localStorage): void {
  Array.from({ length: storage.length }, (_, index) => storage.key(index))
    .filter((key): key is string => key?.startsWith(JOURNEY_STORAGE_PREFIX) === true)
    .forEach((key) => storage.removeItem(key));
}

export function initials(name: string): string {
  return name
    .split('@')[0]
    .split(/[\s._-]+/)
    .filter(Boolean)
    .slice(0, 2)
    .map((part) => part[0])
    .join('')
    .toUpperCase();
}

@Injectable({ providedIn: 'root' })
export class Auth {
  private readonly http = inject(HttpClient);
  private readonly document = inject(DOCUMENT);
  private readonly analytics = inject(Analytics);
  private readonly draft = inject(MigrationDraft);
  private readonly telemetry = inject(Telemetry);
  private readonly me = signal<Me | null>(null);
  private pending: Promise<Me | null> | null = null;

  readonly profile = computed(() => {
    const me = this.me();
    return canEnter(me) ? me : null;
  });
  readonly local = computed(() => this.me()?.authenticated === false && this.me()?.loginRequired === false);
  readonly name = computed(() =>
    this.local() ? LOCAL_NAME : this.profile()?.displayName || this.profile()?.user || '',
  );
  readonly role = computed(() => this.profile()?.role ?? null);
  readonly canMigrate = computed(() => this.role() === 'admin' || this.role() === 'migrador');
  readonly canSeeAll = computed(() => this.role() === 'admin' || this.role() === 'auditor');
  readonly isAdmin = computed(() => this.role() === 'admin');
  readonly home = computed(() => (this.canMigrate() ? '/migrar' : '/historial'));

  load(): Promise<Me | null> {
    this.pending ??= firstValueFrom(this.http.get<Me>(API.me).pipe(catchError(() => of(null)))).then((me) => {
      this.me.set(me);
      this.telemetry.authorize(me?.authenticated === true);
      if (me?.authenticated) {
        this.analytics.once('login');
        this.analytics.once(`rol/${me.role}`);
      }
      return me;
    });
    return this.pending;
  }

  async isAuthenticated(): Promise<boolean> {
    return canEnter(await this.load());
  }

  refresh(): Promise<Me | null> {
    this.pending = null;
    return this.load();
  }

  markJourney(tour: JourneyState): void {
    this.me.update((me) => (me ? { ...me, journeys: { ...me.journeys, tour } } : me));
  }

  markSurveyOffered(): void {
    this.me.update((me) => (me ? { ...me, surveys: { ...me.surveys, ces: { due: false } } } : me));
  }

  expire(): void {
    this.pending = null;
    this.me.set(null);
    this.telemetry.authorize(false);
  }

  signOut(): void {
    this.analytics.event('logout');
    sessionStorage.removeItem(ONCE_KEY);
    forgetJourneys();
    devIdentity.forget();
    this.draft.clear();
    this.expire();
    this.document.location.assign(SIGN_OUT_URL);
  }
}
