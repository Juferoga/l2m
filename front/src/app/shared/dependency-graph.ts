import { ChangeDetectionStrategy, Component, computed, input, output } from '@angular/core';
import type { GraphEdgeKind, GraphNodeKind, ProjectGraph } from '../core/models';

export const NODE_WIDTH = 168;
export const NODE_HEIGHT = 48;
export const COLUMN_GAP = 88;
export const ROW_GAP = 20;
export const PADDING = 16;
export const LANE = 28;

export interface PlacedNode {
  id: string;
  path: string;
  name: string;
  kind: GraphNodeKind;
  level: number;
  x: number;
  y: number;
}

export interface PlacedEdge {
  from: string;
  to: string;
  kind: GraphEdgeKind;
  d: string;
}

export interface GraphLayout {
  width: number;
  height: number;
  nodes: PlacedNode[];
  edges: PlacedEdge[];
}

let sequence = 0;

export const NODE_KIND_LABELS: Record<GraphNodeKind, string> = { program: 'programa', copybook: 'copybook', unit: 'unidad' };
export const EDGE_KIND_LABELS: Record<GraphEdgeKind, string> = { call: 'llama', copy: 'copia', uses: 'usa' };

export function graphLevels(graph: ProjectGraph): Map<string, number> {
  const ids = new Set(graph.nodes.map((node) => node.id));
  const parents = new Map<string, string[]>();
  for (const edge of graph.edges) {
    if (!ids.has(edge.from) || !ids.has(edge.to) || edge.from === edge.to) continue;
    parents.set(edge.to, [...(parents.get(edge.to) ?? []), edge.from]);
  }
  const levels = new Map<string, number>();
  const open = new Set<string>();
  const visit = (id: string): number => {
    const known = levels.get(id);
    if (known !== undefined) return known;
    if (open.has(id)) return -1;
    open.add(id);
    const level = Math.max(-1, ...(parents.get(id) ?? []).map(visit)) + 1;
    open.delete(id);
    levels.set(id, level);
    return level;
  };
  graph.nodes.forEach((node) => visit(node.id));
  return levels;
}

const MAX_LABEL = 19;

function basename(path: string): string {
  const name = path.slice(path.lastIndexOf('/') + 1);
  return name.length > MAX_LABEL ? `${name.slice(0, MAX_LABEL - 1)}…` : name;
}

function edgePath(from: PlacedNode, to: PlacedNode): string {
  const y1 = from.y + NODE_HEIGHT / 2;
  const y2 = to.y + NODE_HEIGHT / 2;
  if (to.level > from.level + 1) {
    const x1 = from.x + NODE_WIDTH;
    const x2 = to.x;
    const bend = COLUMN_GAP / 2;
    const lane = PADDING + 4;
    return `M${x1} ${y1} C${x1 + bend / 2} ${y1} ${x1 + bend / 2} ${lane} ${x1 + bend} ${lane} L${x2 - bend} ${lane} C${x2 - bend / 2} ${lane} ${x2 - bend / 2} ${y2} ${x2} ${y2}`;
  }
  if (to.level > from.level) {
    const x1 = from.x + NODE_WIDTH;
    const x2 = to.x;
    const bend = (x2 - x1) / 2;
    return `M${x1} ${y1} C${x1 + bend} ${y1} ${x2 - bend} ${y2} ${x2} ${y2}`;
  }
  const x1 = from.x + NODE_WIDTH / 2;
  const x2 = to.x + NODE_WIDTH / 2;
  const low = Math.max(from.y, to.y) + NODE_HEIGHT + ROW_GAP;
  return `M${x1} ${from.y + NODE_HEIGHT} C${x1} ${low} ${x2} ${low} ${x2} ${to.y + NODE_HEIGHT}`;
}

export function layoutGraph(graph: ProjectGraph): GraphLayout {
  const levels = graphLevels(graph);
  const columns: PlacedNode[][] = [];
  for (const node of graph.nodes) {
    const level = levels.get(node.id) ?? 0;
    (columns[level] ??= []).push({ id: node.id, path: node.path, name: basename(node.path) || node.id, kind: node.kind, level, x: 0, y: 0 });
  }
  const placed = new Map<string, PlacedNode>();
  const level = (id: string) => levels.get(id) ?? 0;
  const top = graph.edges.some((edge) => levels.has(edge.from) && levels.has(edge.to) && level(edge.to) - level(edge.from) > 1) ? LANE : 0;
  const parentsOf = (id: string) => graph.edges.filter((edge) => edge.to === id).map((edge) => placed.get(edge.from)?.y ?? 0);
  const tallest = Math.max(0, ...columns.map((column) => column?.length ?? 0));
  const span = (count: number) => count * NODE_HEIGHT + Math.max(0, count - 1) * ROW_GAP;
  columns.forEach((column, level) => {
    if (!column) return;
    const weight = (node: PlacedNode) => {
      const ys = parentsOf(node.id);
      return ys.length ? ys.reduce((sum, y) => sum + y, 0) / ys.length : 0;
    };
    column.sort((a, b) => weight(a) - weight(b) || a.name.localeCompare(b.name));
    const offset = (span(tallest) - span(column.length)) / 2;
    column.forEach((node, index) => {
      node.x = PADDING + level * (NODE_WIDTH + COLUMN_GAP);
      node.y = PADDING + top + offset + index * (NODE_HEIGHT + ROW_GAP);
      placed.set(node.id, node);
    });
  });
  const nodes = columns.flat().filter(Boolean);
  const edges = graph.edges.flatMap((edge) => {
    const from = placed.get(edge.from);
    const to = placed.get(edge.to);
    return from && to && from !== to ? [{ from: edge.from, to: edge.to, kind: edge.kind, d: edgePath(from, to) }] : [];
  });
  const hasBackEdges = edges.some((edge) => (placed.get(edge.to)?.level ?? 0) <= (placed.get(edge.from)?.level ?? 0));
  const levelsUsed = columns.length;
  return {
    width: PADDING * 2 + levelsUsed * NODE_WIDTH + Math.max(0, levelsUsed - 1) * COLUMN_GAP,
    height: PADDING * 2 + top + span(tallest) + (hasBackEdges ? ROW_GAP * 2 : 0),
    nodes,
    edges,
  };
}

@Component({
  selector: 'mg-dependency-graph',
  changeDetection: ChangeDetectionStrategy.OnPush,
  templateUrl: './dependency-graph.html',
  styleUrl: './dependency-graph.scss',
})
export class DependencyGraph {
  readonly graph = input<ProjectGraph>({ nodes: [], edges: [] });
  readonly entry = input<string | null>(null);
  readonly selected = input<string | null>(null);
  readonly openNode = output<string>();

  protected readonly layout = computed(() => layoutGraph(this.graph()));
  protected readonly kinds = computed(() => [...new Set(this.graph().edges.map((edge) => edge.kind))]);
  protected readonly nodeKind = NODE_KIND_LABELS;
  protected readonly edgeKind = EDGE_KIND_LABELS;
  protected readonly marker = `mg-arrow-${++sequence}`;
  protected readonly dash: Record<GraphEdgeKind, string | null> = { call: null, copy: '6 4', uses: '2 3' };
  protected readonly width = NODE_WIDTH;
  protected readonly height = NODE_HEIGHT;

  protected readonly summary = computed(() => {
    const { nodes, edges } = this.graph();
    return `Grafo de dependencias: ${nodes.length} módulos y ${edges.length} relaciones.`;
  });

  protected readonly names = computed(() => new Map(this.layout().nodes.map((node) => [node.id, node.name])));
}
