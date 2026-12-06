import { ChangeDetectionStrategy, Component, Injector, afterNextRender, computed, effect, inject, input, model, viewChild } from '@angular/core';
import { MatIconModule } from '@angular/material/icon';
import { MatSnackBar } from '@angular/material/snack-bar';
import { MatTooltipModule } from '@angular/material/tooltip';
import { languageLabel } from '../core/models';
import { CodeEditor } from './code-editor';
import { extensionOf, languageForPath } from './editor-languages';
import { FileTree } from './file-tree';

export interface BrowsedFile {
  path: string;
  content?: string;
}

export interface FileFocus {
  path: string;
  line: number;
}

@Component({
  selector: 'mg-file-browser',
  imports: [MatIconModule, MatTooltipModule, CodeEditor, FileTree],
  changeDetection: ChangeDetectionStrategy.OnPush,
  templateUrl: './file-browser.html',
  styleUrl: './file-browser.scss',
})
export class FileBrowser {
  readonly files = input<readonly BrowsedFile[]>([]);
  readonly entry = input<string | null>(null);
  readonly label = input('Archivos');
  readonly selected = model<string | null>(null);
  readonly focus = input<FileFocus | null>(null);

  private readonly injector = inject(Injector);
  private readonly snackBar = inject(MatSnackBar);
  private readonly editor = viewChild(CodeEditor);

  protected readonly paths = computed(() => this.files().map((file) => file.path));
  protected readonly current = computed(() => {
    const files = this.files();
    const path = this.selected() ?? this.entry();
    return files.find((file) => file.path === path) ?? files[0] ?? null;
  });
  protected readonly language = computed(() => languageForPath(this.current()?.path ?? ''));
  protected readonly languageName = computed(() => {
    const language = this.language();
    return language === 'text' ? extensionOf(this.current()?.path ?? '') || 'texto' : languageLabel(language);
  });

  constructor() {
    effect(() => {
      const focus = this.focus();
      if (focus && this.current()?.path === focus.path) this.highlight(focus.line);
    });
  }

  open(path: string, line?: number): void {
    this.selected.set(path);
    if (line) this.highlight(line);
  }

  private highlight(line: number): void {
    afterNextRender(() => this.editor()?.highlightLine(line, false), { injector: this.injector });
  }

  protected async copy(): Promise<void> {
    const content = this.current()?.content;
    if (!content) return;
    try {
      await navigator.clipboard.writeText(content);
      this.snackBar.open('Archivo copiado al portapapeles', 'OK', { duration: 2500 });
    } catch {
      this.snackBar.open('No se pudo copiar: el navegador bloqueó el portapapeles', 'OK', { duration: 4000 });
    }
  }
}
