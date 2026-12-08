import { ChangeDetectionStrategy, Component, inject, input } from '@angular/core';
import { MatIconModule } from '@angular/material/icon';
import { Router } from '@angular/router';
import { Auth, type Me, ROLE_LABELS, initials, safeReturn } from '../app/core/auth';
import { DEV_PROFILES, chooseDevProfile } from './dev-identity';

@Component({
  selector: 'mg-dev-profiles',
  imports: [MatIconModule],
  changeDetection: ChangeDetectionStrategy.OnPush,
  template: `
    <section aria-labelledby="dev-profiles-title">
      <h2 id="dev-profiles-title">Perfiles de desarrollo</h2>
      <ul>
        @for (profile of profiles; track profile.user) {
          <li>
            <button type="button" class="profile" (click)="enterAs(profile)">
              <span class="avatar" aria-hidden="true">{{ initials(profile.displayName || profile.user) }}</span>
              <span class="who">
                <strong>{{ profile.displayName || profile.user }}</strong>
                <span class="muted">{{ roles[profile.role] }}</span>
              </span>
              <mat-icon aria-hidden="true">arrow_forward</mat-icon>
            </button>
          </li>
        }
      </ul>
    </section>
  `,
  styles: `
    h2 {
      margin: 0 0 12px;
      font: 500 12px/1.4 var(--mg-mono);
      color: var(--mat-sys-on-surface-variant);
      text-transform: uppercase;
    }

    ul {
      display: flex;
      flex-direction: column;
      gap: 8px;
      margin: 0;
      padding: 0;
      list-style: none;
    }

    .profile {
      display: grid;
      grid-template-columns: 40px minmax(0, 1fr) auto;
      gap: 14px;
      align-items: center;
      width: 100%;
      padding: 12px 16px;
      border: 1px solid var(--mat-sys-outline-variant);
      border-radius: var(--mat-sys-corner-small);
      background: #ffffff;
      color: inherit;
      font: inherit;
      text-align: left;
      cursor: pointer;
    }

    .profile:hover {
      border-color: var(--mg-ink);
      background: var(--mat-sys-surface-container-low);
    }

    .profile:focus-visible {
      outline: 2px solid var(--mg-ink);
      outline-offset: 2px;
    }

    .avatar {
      display: flex;
      align-items: center;
      justify-content: center;
      width: 40px;
      height: 40px;
      border: 2px solid var(--mg-ink);
      font-weight: 600;
    }

    .who {
      display: flex;
      flex-direction: column;
      gap: 2px;
    }
  `,
})
export class DevProfiles {
  private readonly auth = inject(Auth);
  private readonly router = inject(Router);

  readonly volver = input<string>();

  protected readonly profiles = DEV_PROFILES;
  protected readonly roles = ROLE_LABELS;
  protected readonly initials = initials;

  protected async enterAs(profile: Me): Promise<void> {
    chooseDevProfile(profile);
    await this.auth.refresh();
    void this.router.navigateByUrl(safeReturn(this.volver()) ?? this.auth.home());
  }
}
