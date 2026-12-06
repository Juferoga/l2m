import type { Args } from '@storybook/angular-vite';
import preview from '../../../.storybook/preview';
import { Brand } from './brand';

const on = (background: string, color: string) => (args: Args) => ({
  props: {
    ...args,
    style: `display: flex; align-items: center; min-height: 160px; padding: 0 56px; background: ${background}; color: ${color}`,
  },
  template: '<div [style]="style"><mg-brand [link]="link" [destination]="destination" /></div>',
});

const meta = preview.meta({
  title: 'Componentes/Brand',
  component: Brand,
  parameters: { layout: 'fullscreen' },
  args: { link: '/', destination: 'inicio' },
});

export const SobreOscuro = meta.story({ render: on('#0e0e0e', '#ffffff') });

export const SobreClaro = meta.story({ render: on('#ffffff', '#0e0e0e') });
