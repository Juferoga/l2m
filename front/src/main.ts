import { bootstrapApplication } from '@angular/platform-browser';
import { App } from './app/app';
import { appConfig } from './app/app.config';
import { signConsole } from './app/core/signature';

signConsole();
bootstrapApplication(App, appConfig).catch((error) => console.error(error));
