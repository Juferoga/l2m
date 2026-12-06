import preview from '../../../../.storybook/preview';
import { Landing } from './landing';

const meta = preview.meta({
  title: 'Páginas/Landing',
  component: Landing,
  parameters: { layout: 'fullscreen' },
});

export const Inicio = meta.story();
