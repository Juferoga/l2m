import { signal } from '@angular/core';
import { applicationConfig } from '@storybook/angular-vite';
import preview from '../../../.storybook/preview';
import { type HeavyLoad, Loading } from '../core/loading';
import { LoadingScreen } from './loading-screen';

function covering(load: HeavyLoad) {
  return applicationConfig({ providers: [{ provide: Loading, useValue: { cover: signal(load), release: () => undefined } }] });
}

const meta = preview.meta({
  title: 'Componentes/Cargador a pantalla completa',
  component: LoadingScreen,
  parameters: { layout: 'fullscreen' },
  render: () => ({
    template: `
      <div style="min-height: 100vh; padding: 96px 56px; background: var(--mg-paper); color: var(--mg-ink)">
        <p style="max-width: 56ch">Las operaciones pesadas que pasan de 2,5 s cubren la pantalla con el fondo animado del menú.</p>
        <mg-loading-screen />
      </div>
    `,
  }),
});

export const EnviandoProyecto = meta.story({
  name: 'Enviando un proyecto',
  decorators: [covering({ label: 'Migrando cooperativa… · En curso · 12 archivos · Parseo', detachable: true })],
});

export const Remigrando = meta.story({
  name: 'Remigrando, sin segundo plano',
  decorators: [covering({ label: 'Migrando cooperativa a Python…' })],
});
