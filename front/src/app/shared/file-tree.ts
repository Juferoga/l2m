import { ChangeDetectionStrategy, Component, computed, input, output, signal } from '@angular/core';
import { MatIconModule } from '@angular/material/icon';

export interface TreeFile {
  kind: 'file';
  name: string;
  path: string;
}

export interface TreeFolder {
  kind: 'folder';
  name: string;
  path: string;
  children: TreeEntry[];
}

export type TreeEntry = TreeFile | TreeFolder;

export interface TreeRow {
  entry: TreeEntry;
  depth: number;
}

function sortEntries(entries: TreeEntry[]): TreeEntry[] {
  return entries.sort((a, b) => (a.kind === b.kind ? a.name.localeCompare(b.name) : a.kind === 'folder' ? -1 : 1));
}

function compact(entry: TreeEntry): TreeEntry {
  if (entry.kind === 'file') return entry;
  let folder = entry;
  while (folder.children.length === 1 && folder.children[0].kind === 'folder') {
    const only: TreeFolder = folder.children[0];
    folder = { ...only, name: `${folder.name}/${only.name}` };
  }
  return { ...folder, children: sortEntries(folder.children.map(compact)) };
}

export function buildTree(paths: readonly string[]): TreeEntry[] {
  const root: TreeFolder = { kind: 'folder', name: '', path: '', children: [] };
  for (const path of paths) {
    const parts = path.split('/').filter(Boolean);
    let folder = root;
    parts.forEach((name, index) => {
      const current = parts.slice(0, index + 1).join('/');
      if (index === parts.length - 1) {
        folder.children.push({ kind: 'file', name, path: current });
        return;
      }
      let next = folder.children.find((child): child is TreeFolder => child.kind === 'folder' && child.name === name);
      if (!next) {
        next = { kind: 'folder', name, path: current, children: [] };
        folder.children.push(next);
      }
      folder = next;
    });
  }
  return sortEntries(root.children.map(compact));
}

export function visibleRows(entries: readonly TreeEntry[], closed: ReadonlySet<string>, depth = 0): TreeRow[] {
  return entries.flatMap((entry) => [
    { entry, depth },
    ...(entry.kind === 'folder' && !closed.has(entry.path) ? visibleRows(entry.children, closed, depth + 1) : []),
  ]);
}

@Component({
  selector: 'mg-file-tree',
  imports: [MatIconModule],
  changeDetection: ChangeDetectionStrategy.OnPush,
  template: `
    <ul [attr.aria-label]="label()">
      @for (row of rows(); track row.entry.path) {
        <li>
          @if (row.entry.kind === 'folder') {
            <button type="button" class="row folder" [style.--depth]="row.depth" [attr.aria-expanded]="!closed().has(row.entry.path)" (click)="toggle(row.entry.path)">
              <mat-icon aria-hidden="true">{{ closed().has(row.entry.path) ? 'chevron_right' : 'expand_more' }}</mat-icon>
              <span class="name">{{ row.entry.name }}</span>
            </button>
          } @else {
            <button
              type="button"
              class="row file"
              [style.--depth]="row.depth"
              [class.active]="row.entry.path === selected()"
              [attr.aria-current]="row.entry.path === selected() ? 'true' : null"
              [title]="row.entry.path"
              (click)="selectFile.emit(row.entry.path)"
            >
              <span class="name">{{ row.entry.name }}</span>
              @if (row.entry.path === entry()) {
                <span class="tag">entrada</span>
              }
            </button>
          }
        </li>
      } @empty {
        <li class="none muted">Sin archivos.</li>
      }
    </ul>
  `,
  styleUrl: './file-tree.scss',
})
export class FileTree {
  readonly paths = input<readonly string[]>([]);
  readonly selected = input<string | null>(null);
  readonly entry = input<string | null>(null);
  readonly label = input('Archivos');
  readonly selectFile = output<string>();

  protected readonly closed = signal<ReadonlySet<string>>(new Set());
  protected readonly tree = computed(() => buildTree(this.paths()));
  protected readonly rows = computed(() => visibleRows(this.tree(), this.closed()));

  protected toggle(path: string): void {
    this.closed.update((current) => {
      const next = new Set(current);
      if (!next.delete(path)) next.add(path);
      return next;
    });
  }
}
