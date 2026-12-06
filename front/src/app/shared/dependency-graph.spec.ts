import { TestBed } from '@angular/core/testing';
import type { ProjectGraph } from '../core/models';
import { makeProject } from '../core/testing';
import { COLUMN_GAP, DependencyGraph, LANE, NODE_HEIGHT, NODE_WIDTH, PADDING, ROW_GAP, graphLevels, layoutGraph } from './dependency-graph';

const cooperativa: ProjectGraph = {
  nodes: [
    { id: 'COOPMAIN', path: 'COOPMAIN.cbl', kind: 'program' },
    { id: 'ALTASOC', path: 'ALTASOC.cbl', kind: 'program' },
    { id: 'CALCINT', path: 'CALCINT.cbl', kind: 'program' },
    { id: 'SOCIO', path: 'copy/SOCIO.cpy', kind: 'copybook' },
    { id: 'PARAMS', path: 'copy/PARAMS.cpy', kind: 'copybook' },
  ],
  edges: [
    { from: 'COOPMAIN', to: 'ALTASOC', kind: 'call' },
    { from: 'COOPMAIN', to: 'CALCINT', kind: 'call' },
    { from: 'COOPMAIN', to: 'SOCIO', kind: 'copy' },
    { from: 'ALTASOC', to: 'SOCIO', kind: 'copy' },
    { from: 'CALCINT', to: 'PARAMS', kind: 'copy' },
    { from: 'CALCINT', to: 'MISSING', kind: 'call' },
  ],
};

describe('dependency graph layout', () => {
  it('assigns levels by the longest path from the roots', () => {
    const levels = graphLevels(cooperativa);
    expect(Object.fromEntries(levels)).toEqual({ COOPMAIN: 0, ALTASOC: 1, CALCINT: 1, SOCIO: 2, PARAMS: 2 });
  });

  it('survives cycles without looping forever', () => {
    const levels = graphLevels({
      nodes: [
        { id: 'A', path: 'a.pas', kind: 'unit' },
        { id: 'B', path: 'b.pas', kind: 'unit' },
      ],
      edges: [
        { from: 'A', to: 'B', kind: 'uses' },
        { from: 'B', to: 'A', kind: 'uses' },
      ],
    });
    expect([...levels.values()].sort()).toEqual([0, 1]);
  });

  it('places nodes in columns and drops edges to unknown nodes', () => {
    const layout = layoutGraph(cooperativa);
    const at = (id: string) => layout.nodes.find((node) => node.id === id)!;
    expect(at('COOPMAIN').x).toBe(PADDING);
    expect(at('ALTASOC').x).toBe(PADDING + NODE_WIDTH + COLUMN_GAP);
    expect(at('SOCIO').x).toBe(PADDING + 2 * (NODE_WIDTH + COLUMN_GAP));
    expect(at('CALCINT').y - at('ALTASOC').y).toBe(NODE_HEIGHT + ROW_GAP);
    expect(at('COOPMAIN').y).toBe(PADDING + LANE + (NODE_HEIGHT + ROW_GAP) / 2);
    expect(layout.edges.find((edge) => edge.to === 'SOCIO' && edge.from === 'COOPMAIN')?.d).toContain(`L${PADDING + 2 * (NODE_WIDTH + COLUMN_GAP) - COLUMN_GAP / 2} ${PADDING + 4}`);
    expect(at('SOCIO').name).toBe('SOCIO.cpy');
    expect(layout.edges.length).toBe(5);
    expect(layout.edges[0].d.startsWith(`M${PADDING + NODE_WIDTH} `)).toBe(true);
    expect(layout.width).toBe(PADDING * 2 + 3 * NODE_WIDTH + 2 * COLUMN_GAP);
    expect(layout.height).toBe(PADDING * 2 + LANE + 2 * NODE_HEIGHT + ROW_GAP);
  });

  it('renders boxes, marks the entry and reports clicks', async () => {
    const fixture = TestBed.createComponent(DependencyGraph);
    fixture.componentRef.setInput('graph', makeProject().result!.report.graph);
    fixture.componentRef.setInput('entry', 'COOPMAIN.cbl');
    await fixture.whenStable();
    const element: HTMLElement = fixture.nativeElement;
    const opened: string[] = [];
    fixture.componentInstance.openNode.subscribe((path) => opened.push(path));
    expect(element.querySelector('svg')?.getAttribute('aria-label')).toBe('Grafo de dependencias: 3 módulos y 3 relaciones.');
    expect(element.querySelectorAll('.node').length).toBe(3);
    expect(element.querySelector('.node.entry')?.textContent).toContain('entrada');
    expect(element.querySelectorAll('.edge.copy').length).toBe(2);
    expect(element.querySelector('.sr-only')?.textContent).toContain('COOPMAIN.cbl llama CALCINT.cbl');
    element.querySelectorAll<SVGGElement>('.node')[2].dispatchEvent(new MouseEvent('click'));
    expect(opened).toEqual(['copy/SOCIO.cpy']);
  });
});
