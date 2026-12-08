import { inject, signal } from '@angular/core';
import { Analytics } from '../core/analytics';
import { Api } from '../core/api';
import { type UiError, describeError } from '../core/errors';
import { Loading } from '../core/loading';
import type { ProjectJob } from '../core/models';
import { Telemetry } from '../core/telemetry';
import { downloadBlob } from './format';

export function projectZipName(project: ProjectJob): string {
  return `${project.request.projectName}-${project.request.targetLanguage}.zip`;
}

export function injectProjectDownload() {
  const api = inject(Api);
  const telemetry = inject(Telemetry);
  const analytics = inject(Analytics);
  const loading = inject(Loading);
  const downloading = signal(false);
  const error = signal<UiError | null>(null);

  return {
    downloading: downloading.asReadonly(),
    error: error.asReadonly(),
    download(project: ProjectJob, scope?: string): void {
      if (downloading()) return;
      downloading.set(true);
      error.set(null);
      telemetry.track('project_download');
      analytics.event('descargar/proyecto');
      const name = projectZipName(project);
      loading.track(api.downloadProject(project.id, name, scope), { label: `Descargando ${name}…`, detachable: true }).subscribe({
        next: ({ blob, fileName }) => {
          downloadBlob(fileName, blob);
          downloading.set(false);
        },
        error: (failure: unknown) => {
          error.set(describeError(failure));
          downloading.set(false);
        },
      });
    },
  };
}
