import { ChangeDetectionStrategy, Component, computed, inject, signal, type Signal } from '@angular/core';
import { toObservable, toSignal } from '@angular/core/rxjs-interop';
import { MatButtonModule } from '@angular/material/button';
import { MatIconModule } from '@angular/material/icon';
import { MatPaginatorModule, type PageEvent } from '@angular/material/paginator';
import { MatProgressBarModule } from '@angular/material/progress-bar';
import { MatTableModule } from '@angular/material/table';
import { debounceTime, filter, finalize, map, tap } from 'rxjs';
import { Api } from '../../core/api';
import { Auth, ROLES, ROLE_LABELS } from '../../core/auth';
import { USER_NOT_FOUND_MESSAGE, type UiError, describeError } from '../../core/errors';
import type { Role, User } from '../../core/models';
import { formatShortDate } from '../../shared/format';

export const SEARCH_DEBOUNCE_MS = 300;

@Component({
  selector: 'mg-users',
  imports: [MatIconModule, MatTableModule, MatButtonModule, MatPaginatorModule, MatProgressBarModule],
  changeDetection: ChangeDetectionStrategy.OnPush,
  templateUrl: './users.html',
  styleUrls: ['../history/history.scss', './users.scss'],
})
export class Users {
  private readonly api = inject(Api);
  private readonly auth = inject(Auth);

  protected readonly columns = ['user', 'role', 'createdAt', 'lastSeenAt'];
  protected readonly roles = ROLES;
  protected readonly roleLabels = ROLE_LABELS;
  protected readonly pageSizes = [10, 20, 50];
  protected readonly formatDate = formatShortDate;
  protected readonly me = computed(() => this.auth.profile()?.user.toLowerCase() ?? '');
  protected readonly byEmail = (_index: number, user: User) => user.email;

  readonly query = signal('');
  readonly pageIndex = signal(0);
  readonly pageSize = signal(20);
  readonly search: Signal<string> = toSignal(
    toObservable(this.query).pipe(
      debounceTime(SEARCH_DEBOUNCE_MS),
      map((value) => value.trim()),
      filter((value) => value !== this.search()),
      tap(() => this.pageIndex.set(0)),
    ),
    { initialValue: '' },
  );

  private readonly list = this.api.users(
    () => this.search(),
    () => ({ index: this.pageIndex(), size: this.pageSize() }),
  );

  protected readonly users = this.list.resource;
  readonly rows = computed(() => (this.users.hasValue() ? this.users.value() : []));
  readonly total = computed(() => Math.max(this.list.total(), this.rows().length));
  readonly saving = signal<ReadonlySet<string>>(new Set());
  readonly failure = signal<UiError | null>(null);
  protected readonly error = computed(() => {
    const error = this.users.error();
    return error ? describeError(error) : null;
  });

  protected paginate(event: PageEvent): void {
    this.pageIndex.set(event.pageIndex);
    this.pageSize.set(event.pageSize);
  }

  changeRole(user: User, role: Role): void {
    if (role === user.role || user.pinned) return;
    const previous = user.role;
    this.failure.set(null);
    this.patch(user.email, { role });
    this.saving.update((emails) => new Set(emails).add(user.email));
    this.api
      .setRole(user.email, role)
      .pipe(
        finalize(() =>
          this.saving.update((emails) => {
            const next = new Set(emails);
            next.delete(user.email);
            return next;
          }),
        ),
      )
      .subscribe({
        next: (updated) => {
          if (updated?.email === user.email) this.patch(user.email, updated);
          if (user.email.toLowerCase() === this.me()) void this.auth.refresh();
        },
        error: (error: unknown) => {
          this.patch(user.email, { role: previous });
          this.failure.set(describeError(error, USER_NOT_FOUND_MESSAGE));
        },
      });
  }

  private patch(email: string, changes: Partial<User>): void {
    this.users.value.update((users) => users.map((user) => (user.email === email ? { ...user, ...changes } : user)));
  }
}
