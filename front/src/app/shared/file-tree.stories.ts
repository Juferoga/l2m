import { fn } from 'storybook/test';
import preview from '../../../.storybook/preview';
import { FileTree } from './file-tree';

const java = [
  'README.md',
  'pom.xml',
  'src/main/java/app/migrated/Altasoc.java',
  'src/main/java/app/migrated/Application.java',
  'src/main/java/app/migrated/Calcint.java',
  'src/main/java/app/migrated/Cierre.java',
  'src/main/java/app/migrated/Coopmain.java',
  'src/main/java/app/migrated/Parametros.java',
  'src/main/java/app/migrated/TablaSocios.java',
  'src/main/resources/application.properties',
];

const meta = preview.meta({
  title: 'Componentes/Árbol de archivos',
  component: FileTree,
  args: { selectFile: fn(), label: 'Archivos generados' },
  render: (args) => ({
    props: args,
    template: '<mg-file-tree style="width: 300px; border: 1px solid #0e0e0e; background: #fff" [paths]="paths" [selected]="selected" [entry]="entry" [label]="label" (selectFile)="selectFile($event)" />',
  }),
});

export const ProyectoJava = meta.story({
  name: 'Proyecto Java',
  args: { paths: java, entry: 'src/main/java/app/migrated/Coopmain.java', selected: 'src/main/java/app/migrated/Coopmain.java' },
});

export const Ejemplo = meta.story({
  args: { paths: ['ALTASOC.cbl', 'CALCINT.cbl', 'CIERRE.cbl', 'COOPMAIN.cbl', 'copy/PARAMS.cpy', 'copy/SOCIO.cpy'], entry: null, selected: 'CALCINT.cbl' },
});

export const Vacio = meta.story({ name: 'Vacío', args: { paths: [], entry: null, selected: null } });
