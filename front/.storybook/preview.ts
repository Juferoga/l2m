import { inject, provideAppInitializer } from '@angular/core';
import { MatIconRegistry } from '@angular/material/icon';
import { provideRouter } from '@angular/router';
import addonA11y from '@storybook/addon-a11y';
import addonDocs from '@storybook/addon-docs';
import { applicationConfig, definePreview } from '@storybook/angular-vite';

export default definePreview({
  addons: [addonA11y(), addonDocs()],
  decorators: [
    applicationConfig({
      providers: [
        provideRouter([]),
        provideAppInitializer(() => {
          inject(MatIconRegistry).setDefaultFontSetClass('material-symbols-outlined');
        }),
      ],
    }),
  ],
  parameters: {
    layout: 'padded',
    controls: { expanded: true },
    options: { storySort: { order: ['Fundamentos', 'Componentes', 'Páginas'] } },
  },
});
