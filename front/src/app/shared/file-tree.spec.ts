import { TestBed } from '@angular/core/testing';
import { FileTree, type TreeEntry, buildTree, visibleRows } from './file-tree';

const paths = ['src/main/java/app/migrated/Coopmain.java', 'pom.xml', 'src/main/java/app/migrated/Socio.java', 'src/main/resources/application.properties', 'README.md'];

function names(entries: TreeEntry[]): string[] {
  return entries.map((entry) => (entry.kind === 'folder' ? `${entry.name}/[${names(entry.children).join(',')}]` : entry.name));
}

describe('file tree', () => {
  it('builds folders first, sorts names and compacts single-folder chains', () => {
    expect(names(buildTree(paths))).toEqual([
      'src/main/[java/app/migrated/[Coopmain.java,Socio.java],resources/[application.properties]]',
      'pom.xml',
      'README.md',
    ]);
  });

  it('hides the children of closed folders', () => {
    const tree = buildTree(paths);
    expect(visibleRows(tree, new Set()).length).toBe(8);
    const rows = visibleRows(tree, new Set(['src/main/java/app/migrated']));
    expect(rows.map((row) => `${row.depth}:${row.entry.name}`)).toEqual(['0:src/main', '1:java/app/migrated', '1:resources', '2:application.properties', '0:pom.xml', '0:README.md']);
  });

  it('renders the entry tag, toggles folders and emits the chosen file', async () => {
    const fixture = TestBed.createComponent(FileTree);
    fixture.componentRef.setInput('paths', paths);
    fixture.componentRef.setInput('entry', paths[0]);
    fixture.componentRef.setInput('selected', 'pom.xml');
    await fixture.whenStable();
    const element: HTMLElement = fixture.nativeElement;
    const chosen: string[] = [];
    fixture.componentInstance.selectFile.subscribe((path) => chosen.push(path));
    expect(element.querySelector('.tag')?.closest('button')?.textContent).toContain('Coopmain.java');
    expect(element.querySelector('[aria-current="true"]')?.textContent).toContain('pom.xml');
    element.querySelector<HTMLButtonElement>('.folder')!.click();
    await fixture.whenStable();
    expect(element.querySelectorAll('.file').length).toBe(2);
    element.querySelector<HTMLButtonElement>('.file')!.click();
    expect(chosen).toEqual(['pom.xml']);
  });
});
