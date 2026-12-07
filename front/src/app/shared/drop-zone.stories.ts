import { fn } from 'storybook/test';
import preview from '../../../.storybook/preview';
import { DropZone } from './drop-zone';

const meta = preview.meta({
  title: 'Componentes/Zona de carga',
  component: DropZone,
  args: { fileChange: fn(), hint: 'Máximo 5 MiB · .cbl .cob .cpy .cobol', disabled: false, file: null },
  render: (args) => ({
    props: args,
    template: '<mg-drop-zone style="max-width: 760px" [file]="file" [hint]="hint" [disabled]="disabled" (fileChange)="fileChange($event)" />',
  }),
});

export const Vacia = meta.story({ name: 'Vacía' });

export const ConArchivo = meta.story({
  name: 'Con archivo',
  args: { file: new File([new Uint8Array(48_213)], 'cooperativa.zip', { type: 'application/zip' }) },
});

export const Deshabilitada = meta.story({ args: { disabled: true } });
