import { fn } from 'storybook/test';
import preview from '../../../.storybook/preview';
import { PROJECT_SAMPLES } from '../../mock/project-samples';
import { SampleCatalog } from './sample-catalog';

const meta = preview.meta({
  title: 'Componentes/Ejemplos de proyecto',
  component: SampleCatalog,
  args: { samples: PROJECT_SAMPLES, initialLanguage: null, target: 'java', downloading: null, pick: fn(), download: fn(), github: fn() },
  render: (args) => ({
    props: args,
    template: `
      <mg-sample-catalog
        style="max-width: 720px"
        [samples]="samples"
        [language]="initialLanguage"
        [target]="target"
        [downloading]="downloading"
        (pick)="pick($event)"
        (download)="download($event)"
        (github)="github($event)"
      />
    `,
  }),
});

export const Todos = meta.story();

export const SoloCobol = meta.story({
  name: 'Solo COBOL',
  args: { initialLanguage: 'cobol', target: 'go' },
});

export const Descargando = meta.story({
  args: { downloading: 'cooperativa-cobol' },
});

export const SinEjemplos = meta.story({
  name: 'Sin ejemplos',
  args: { samples: [] },
});
