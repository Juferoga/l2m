import preview from '../../../../.storybook/preview';
import { Login } from './login';

const meta = preview.meta({
  title: 'Páginas/Ingresar',
  component: Login,
  parameters: { layout: 'fullscreen' },
});

export const ConGoogle = meta.story({ name: 'Con Google' });
