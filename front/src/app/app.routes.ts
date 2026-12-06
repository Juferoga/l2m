import { Routes } from '@angular/router';
import { adminGuard, authGuard, guestGuard, migrateGuard } from './core/auth-guard';

export const routes: Routes = [
  { path: '', pathMatch: 'full', title: 'Legacy2Modern', data: { scene: true }, loadComponent: () => import('./pages/landing/landing').then((m) => m.Landing) },
  { path: 'ingresar', canActivate: [guestGuard], title: 'Ingresar · Legacy2Modern', data: { scene: true }, loadComponent: () => import('./pages/login/login').then((m) => m.Login) },
  { path: 'privacidad', title: 'Privacidad · Legacy2Modern', loadComponent: () => import('./pages/privacy/privacy').then((m) => m.Privacy) },
  {
    path: '',
    canActivateChild: [authGuard],
    loadComponent: () => import('./shell/shell').then((m) => m.Shell),
    children: [
      { path: 'migrar', canActivate: [migrateGuard], title: 'Migrar · Legacy2Modern', loadComponent: () => import('./pages/migrate/migrate').then((m) => m.Migrate) },
      {
        path: 'migrar/proyecto',
        canActivate: [migrateGuard],
        title: 'Migrar proyecto · Legacy2Modern',
        loadComponent: () => import('./pages/migrate-project/migrate-project').then((m) => m.MigrateProject),
      },
      { path: 'historial', title: 'Historial · Legacy2Modern', loadComponent: () => import('./pages/history/history').then((m) => m.History) },
      {
        path: 'historial/proyectos',
        title: 'Proyectos · Legacy2Modern',
        loadComponent: () => import('./pages/project-history/project-history').then((m) => m.ProjectHistory),
      },
      {
        path: 'historial/proyectos/:id',
        title: 'Proyecto · Legacy2Modern',
        loadComponent: () => import('./pages/project-detail/project-detail').then((m) => m.ProjectDetail),
      },
      { path: 'historial/:id', title: 'Detalle · Legacy2Modern', loadComponent: () => import('./pages/job-detail/job-detail').then((m) => m.JobDetail) },
      { path: 'reglas', title: 'Reglas · Legacy2Modern', loadComponent: () => import('./pages/rules/rules').then((m) => m.Rules) },
      { path: 'metricas', title: 'Métricas · Legacy2Modern', loadComponent: () => import('./pages/metrics/metrics').then((m) => m.Metrics) },
      { path: 'admin/usuarios', canActivate: [adminGuard], title: 'Usuarios · Legacy2Modern', loadComponent: () => import('./pages/users/users').then((m) => m.Users) },
    ],
  },
  { path: '**', redirectTo: '' },
];
