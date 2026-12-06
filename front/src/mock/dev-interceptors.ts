import type { HttpInterceptorFn } from '@angular/common/http';
import type { DevIdentity } from '../app/core/auth';
import { forgetDevProfile } from './dev-identity';
import { DevProfiles } from './dev-profiles';
import { identityMock } from './identity-mock';
import { projectMock } from './project-mock';

export const devInterceptors: HttpInterceptorFn[] = [identityMock, projectMock];

export const devIdentity: DevIdentity = {
  login: DevProfiles,
  forget: forgetDevProfile,
};
