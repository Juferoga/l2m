import { type ComponentFixture, TestBed } from '@angular/core/testing';
import { By } from '@angular/platform-browser';
import type { ProjectSample } from '../core/models';
import { SampleCatalog, coverageLabel, githubUrl, sampleSize } from './sample-catalog';

const house: ProjectSample = { id: 'cooperativa-cobol', sourceLanguage: 'cobol', title: 'Cooperativa', files: [{ path: 'A.cbl', content: 'x' }], nivel: 'medio', cobertura: { java: 0.473, go: 0.5 }, descargable: true };
const corpus: ProjectSample = {
  id: 'dmvc-articles-crud',
  sourceLanguage: 'delphi',
  title: 'Artículos CRUD',
  files: [],
  archivos: 10,
  lineas: 890,
  nivel: 'dificil',
  cobertura: { java: 0.1377 },
  github: 'https://github.com/o/r/tree/abc/samples/articles_crud_server',
  descargable: false,
};
const plain: ProjectSample = { id: 'facturacion-delphi', sourceLanguage: 'delphi', title: 'Facturación', files: [], nivel: 'basico', cobertura: null, descargable: true };

describe('SampleCatalog', () => {
  let fixture: ComponentFixture<SampleCatalog>;
  let element: HTMLElement;

  beforeEach(() => {
    fixture = TestBed.createComponent(SampleCatalog);
    fixture.componentRef.setInput('samples', [house, corpus, plain]);
    fixture.componentRef.setInput('language', 'delphi');
    fixture.detectChanges();
    element = fixture.nativeElement;
  });

  const titles = () => [...element.querySelectorAll('.item-title')].map((title) => title.textContent);
  const filter = (index: number, value: string | null) => {
    fixture.debugElement.queryAll(By.css('mat-button-toggle-group'))[index].triggerEventHandler('change', { value });
    fixture.detectChanges();
  };

  it('starts on the given language and filters by level with labelled toggle groups', () => {
    expect(titles()).toEqual(['Artículos CRUD', 'Facturación']);
    expect(element.querySelector('.count')?.textContent).toBe('2 de 3 ejemplos');
    const groups = [...element.querySelectorAll('mat-button-toggle-group')];
    expect(groups.map((group) => element.querySelector(`#${group.getAttribute('aria-labelledby')}`)?.textContent)).toEqual(['Lenguaje', 'Nivel']);
    filter(1, 'dificil');
    expect(titles()).toEqual(['Artículos CRUD']);
    filter(0, null);
    filter(1, 'medio');
    expect(titles()).toEqual(['Cooperativa']);
    filter(0, 'delphi');
    expect(titles()).toEqual([]);
    expect(element.querySelector('.empty')?.textContent).toContain('No hay ejemplos');
  });

  it('offers the zip for house samples and the pinned GitHub folder for corpus ones', () => {
    const picked: ProjectSample[] = [];
    const downloads: ProjectSample[] = [];
    const visits: ProjectSample[] = [];
    fixture.componentInstance.pick.subscribe((sample) => picked.push(sample));
    fixture.componentInstance.download.subscribe((sample) => downloads.push(sample));
    fixture.componentInstance.github.subscribe((sample) => visits.push(sample));
    const [repoItem, houseItem] = [...element.querySelectorAll<HTMLElement>('.item')];

    const link = repoItem.querySelector<HTMLAnchorElement>('a')!;
    expect(link.href).toBe(corpus.github);
    expect(link.rel).toBe('noopener noreferrer');
    expect(link.textContent).toContain('se abre en otra pestaña');
    link.addEventListener('click', (event) => event.preventDefault());
    link.click();
    expect(visits).toEqual([corpus]);
    expect(repoItem.querySelector('.level .pips')).not.toBeNull();
    expect(repoItem.querySelector('.level')?.getAttribute('data-rank')).toBe('3');

    const buttons = [...houseItem.querySelectorAll('button')];
    expect(buttons.map((button) => button.textContent?.trim())).toEqual(['Usar ejemplo', 'download Descargar .zip']);
    buttons[1].click();
    buttons[0].click();
    expect(downloads).toEqual([plain]);
    expect(picked).toEqual([plain]);
    expect(houseItem.querySelector('a')).toBeNull();
    expect(element.querySelector('.notes')?.textContent).toContain('200 archivos');

    fixture.componentRef.setInput('downloading', plain.id);
    fixture.detectChanges();
    const busy = [...houseItem.querySelectorAll('button')][1];
    expect(busy.disabled).toBe(true);
    expect(busy.textContent).toContain('Descargando…');
  });

  it('labels coverage on the chosen target and falls back to Java', () => {
    expect(coverageLabel(house, 'go')).toBe('≈ 50 % traducido en Go');
    expect(coverageLabel(house, 'rust')).toBe('≈ 47 % traducido en Java');
    expect(coverageLabel(plain, 'java')).toBeNull();
    expect(sampleSize(corpus)).toBe('10 archivos · 890 líneas');
    expect(sampleSize(house)).toBe('1 archivo');
    expect(githubUrl(house)).toBeNull();
  });
});
