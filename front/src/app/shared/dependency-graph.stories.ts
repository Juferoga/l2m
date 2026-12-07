import { fn } from 'storybook/test';
import preview from '../../../.storybook/preview';
import type { ProjectGraph } from '../core/models';
import { DependencyGraph } from './dependency-graph';

const cooperativa: ProjectGraph = {
  nodes: [
    { id: 'ALTASOC', path: 'ALTASOC.cbl', kind: 'program' },
    { id: 'CALCINT', path: 'CALCINT.cbl', kind: 'program' },
    { id: 'CIERRE', path: 'CIERRE.cbl', kind: 'program' },
    { id: 'COOPMAIN', path: 'COOPMAIN.cbl', kind: 'program' },
    { id: 'PARAMS', path: 'copy/PARAMS.cpy', kind: 'copybook' },
    { id: 'SOCIO', path: 'copy/SOCIO.cpy', kind: 'copybook' },
  ],
  edges: [
    { from: 'ALTASOC', to: 'SOCIO', kind: 'copy' },
    { from: 'CALCINT', to: 'PARAMS', kind: 'copy' },
    { from: 'CALCINT', to: 'SOCIO', kind: 'copy' },
    { from: 'CIERRE', to: 'PARAMS', kind: 'copy' },
    { from: 'CIERRE', to: 'SOCIO', kind: 'copy' },
    { from: 'COOPMAIN', to: 'ALTASOC', kind: 'call' },
    { from: 'COOPMAIN', to: 'CALCINT', kind: 'call' },
    { from: 'COOPMAIN', to: 'CIERRE', kind: 'call' },
    { from: 'COOPMAIN', to: 'SOCIO', kind: 'copy' },
  ],
};

const facturacion: ProjectGraph = {
  nodes: [
    { id: 'Descuentos', path: 'descuentos.pas', kind: 'unit' },
    { id: 'Facturacion', path: 'facturacion.pas', kind: 'program' },
    { id: 'Impuestos', path: 'impuestos.pas', kind: 'unit' },
  ],
  edges: [
    { from: 'Facturacion', to: 'Impuestos', kind: 'uses' },
    { from: 'Facturacion', to: 'Descuentos', kind: 'uses' },
  ],
};

const meta = preview.meta({
  title: 'Componentes/Grafo de dependencias',
  component: DependencyGraph,
  args: { openNode: fn(), selected: null },
  render: (args) => ({
    props: args,
    template: '<mg-dependency-graph style="max-width: 1000px" [graph]="graph" [entry]="entry" [selected]="selected" (openNode)="openNode($event)" />',
  }),
});

export const Cobol = meta.story({ name: 'COBOL', args: { graph: cooperativa, entry: 'COOPMAIN.cbl' } });

export const Delphi = meta.story({ args: { graph: facturacion, entry: 'facturacion.pas' } });

export const Seleccionado = meta.story({ args: { graph: cooperativa, entry: 'COOPMAIN.cbl', selected: 'CALCINT.cbl' } });

export const Vacio = meta.story({ name: 'Vacío', args: { graph: { nodes: [], edges: [] }, entry: null } });
