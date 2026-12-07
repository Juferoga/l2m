import { NgComponentOutlet } from '@angular/common';
import { ChangeDetectionStrategy, Component, computed, input } from '@angular/core';
import { MatIconModule } from '@angular/material/icon';
import { RouterLink } from '@angular/router';
import { signInUrl } from '../../core/auth';
import { devIdentity } from '../../core/dev-interceptors';
import { Brand } from '../../shared/brand';
import { ShaderBackdrop } from '../../shared/shader-backdrop';

@Component({
  selector: 'mg-login',
  imports: [NgComponentOutlet, RouterLink, MatIconModule, Brand, ShaderBackdrop],
  changeDetection: ChangeDetectionStrategy.OnPush,
  templateUrl: './login.html',
  styleUrl: './login.scss',
})
export class Login {
  readonly volver = input<string>();

  protected readonly googleUrl = computed(() => signInUrl(this.volver()));
  protected readonly devLogin = devIdentity.login;
}
