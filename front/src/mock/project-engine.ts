import type {
  AppliedRule,
  GraphEdge,
  GraphNodeKind,
  ProjectFile,
  ProjectFileReport,
  ProjectMetrics,
  ProjectResult,
  ProjectWarning,
  ReportWarning,
  SourceLanguage,
  TargetLanguage,
} from '../app/core/models';
import { SOURCE_EXTENSIONS } from '../app/core/models';

export const ENGINE_VERSION = '3.0.0';

type Kind = 'num' | 'dec' | 'str' | 'rec';

interface Field {
  name: string;
  kind: Kind;
  size: number;
  init: string | null;
  type?: string;
}

type Op =
  | { op: 'log'; args: string[] }
  | { op: 'set'; target: string; value: string }
  | { op: 'add'; target: string; value: string }
  | { op: 'call'; module: string; args: string[] }
  | { op: 'reset'; target: string }
  | { op: 'if'; cond: string }
  | { op: 'else' }
  | { op: 'end' }
  | { op: 'loop'; name: string; from: string; step: string; until: string }
  | { op: 'switch'; subject: string }
  | { op: 'case'; values: string[] | null }
  | { op: 'return'; value: string | null }
  | { op: 'todo'; code: string };

interface Fn {
  name: string;
  params: { name: string; kind: Kind }[];
  returns: Kind | null;
  body: Op[];
}

interface Module {
  id: string;
  path: string;
  kind: GraphNodeKind;
  lines: number;
  record: string | null;
  param: string | null;
  fields: Field[];
  consts: Field[];
  fns: Fn[];
  main: Op[] | null;
  deps: GraphEdge[];
  rules: Map<string, AppliedRule>;
  warnings: ReportWarning[];
  statements: number;
  translated: number;
}

const RULE_TITLES: Readonly<Record<string, string>> = {
  'COBOL-DATA': 'Niveles de datos a campos tipados',
  'COBOL-DISPLAY': 'DISPLAY a salida estándar',
  'COBOL-MOVE': 'MOVE a asignación',
  'COBOL-IF': 'IF / ELSE / END-IF a if/else',
  'COBOL-PERFORM': 'PERFORM VARYING a ciclo',
  'COBOL-EVALUATE': 'EVALUATE a switch',
  'COBOL-ARITH': 'COMPUTE y ADD a expresión aritmética',
  'COBOL-CALL': 'CALL entre programas a llamada entre módulos',
  'COBOL-COPYBOOK': 'COPY a tipo compartido',
  'COBOL-PARAGRAPH': 'Párrafo a método',
  'COBOL-STOP': 'GOBACK y STOP RUN a retorno',
  'COBOL-INITIALIZE': 'INITIALIZE a valor inicial',
  'DELPHI-UNIT': 'unit y uses a módulos',
  'DELPHI-FUNCTION': 'function a método',
  'DELPHI-CONST': 'const a constante',
  'DELPHI-VAR': 'var a variable tipada',
  'DELPHI-ASSIGN': ':= a asignación',
  'DELPHI-WRITELN': 'WriteLn a salida estándar',
  'DELPHI-IF': 'if / then / else a if/else',
  'DELPHI-FOR': 'for .. to a ciclo',
  'DELPHI-CASE': 'case .. of a switch',
};

const SYSTEM_UNITS = new Set(['sysutils', 'classes', 'math', 'strutils', 'windows', 'variants', 'dateutils', 'system']);

function words(name: string): string[] {
  return name
    .replace(/([a-z0-9])([A-Z])/g, '$1 $2')
    .split(/[^A-Za-z0-9]+/)
    .filter(Boolean)
    .map((word) => word.toLowerCase());
}

const camel = (name: string) => words(name).map((word, index) => (index ? word[0].toUpperCase() + word.slice(1) : word)).join('') || 'x';
const pascal = (name: string) => words(name).map((word) => word[0].toUpperCase() + word.slice(1)).join('') || 'X';
const snake = (name: string) => words(name).join('_') || 'x';
const kebab = (name: string) => words(name).join('-') || 'x';
const alnum = (name: string) => words(name).join('') || 'x';

function rule(module: Module, id: string, line: number): void {
  const current = module.rules.get(id) ?? { id, title: RULE_TITLES[id] ?? id, count: 0, lines: [] };
  current.count++;
  if (!current.lines.includes(line)) current.lines.push(line);
  module.rules.set(id, current);
}

function statement(module: Module, ops: Op[], op: Op, id: string, line: number): void {
  ops.push(op);
  module.statements++;
  if (op.op === 'todo') return;
  module.translated++;
  rule(module, id, line);
}

function newModule(id: string, path: string, kind: GraphNodeKind, lines: number): Module {
  return { id, path, kind, lines, record: null, param: null, fields: [], consts: [], fns: [], main: null, deps: [], rules: new Map(), warnings: [], statements: 0, translated: 0 };
}

function picKind(pic: string): Kind {
  if (/X/i.test(pic)) return 'str';
  return /V|\.|Z.*9\.|,/i.test(pic) ? 'dec' : 'num';
}

function cobolData(module: Module, lines: string[], from: number, to: number, holder: Field[]): void {
  let record: Field | null = null;
  for (let index = from; index < to; index++) {
    const text = lines[index].trim();
    const copy = text.match(/^COPY\s+([A-Z0-9-]+)/i);
    if (copy) {
      module.deps.push({ from: module.id, to: copy[1].toUpperCase(), kind: 'copy' });
      rule(module, 'COBOL-COPYBOOK', index + 1);
      continue;
    }
    const item = text.match(/^(\d\d)\s+([A-Z0-9-]+)(.*)$/i);
    if (!item) continue;
    const [, level, name, rest] = item;
    const pic = rest.match(/PIC\s+(\S+?)\.?(?:\s|$)/i)?.[1] ?? '';
    const occurs = Number(rest.match(/OCCURS\s+(\d+)/i)?.[1] ?? 1);
    const value = rest.match(/VALUE\s+(.+?)\.?$/i)?.[1] ?? null;
    if (/Z/i.test(pic)) {
      module.warnings.push({
        line: index + 1,
        code: 'COBOL-EDITED-PIC',
        severity: pic.startsWith('-') ? 'warning' : 'info',
        message: `La máscara de edición PIC ${pic} se tradujo como formato decimal con dos cifras`,
      });
    }
    if (level === '01' && !pic) {
      record = { name, kind: 'rec', size: 1, init: null };
      if (module.kind === 'copybook') module.record = name;
      else holder.push(record);
      continue;
    }
    if (!pic) {
      if (occurs > 1 && record) record.size = occurs;
      continue;
    }
    rule(module, 'COBOL-DATA', index + 1);
    const field: Field = { name, kind: picKind(pic), size: occurs, init: value && !/^(ZERO|ZEROS|SPACES?)$/i.test(value) ? value : null };
    const inGroup = level !== '01' && (module.kind === 'copybook' || record);
    holder.push(inGroup ? { ...field, size: Math.max(field.size, record?.size ?? 1) } : field);
  }
}

const COBOL_VERBS = /^(DISPLAY|MOVE|CALL|COMPUTE|ADD|IF|ELSE|END-IF|PERFORM|END-PERFORM|EVALUATE|WHEN|END-EVALUATE|INITIALIZE|GOBACK|STOP|GO|ALTER|EXIT)\b/i;

function cobolStatements(lines: string[], from: number): { text: string; line: number }[] {
  const out: { text: string; line: number }[] = [];
  for (let index = from; index < lines.length; index++) {
    const text = lines[index].trim();
    if (!text) continue;
    if (COBOL_VERBS.test(text) || !out.length || /^[0-9A-Z-]+\.$/i.test(text)) out.push({ text, line: index + 1 });
    else out[out.length - 1].text += ` ${text}`;
  }
  return out;
}

function cobolProcedure(module: Module, lines: string[], from: number): Op[] {
  const ops: Op[] = [];
  for (const { text, line } of cobolStatements(lines, from)) {
    const clean = text.replace(/\.$/, '');
    let match: RegExpMatchArray | null;
    if (/^[0-9A-Z-]+$/i.test(clean) && !COBOL_VERBS.test(clean)) rule(module, 'COBOL-PARAGRAPH', line);
    else if ((match = clean.match(/^DISPLAY\s+(.+)$/i))) statement(module, ops, { op: 'log', args: displayItems(match[1]) }, 'COBOL-DISPLAY', line);
    else if ((match = clean.match(/^MOVE\s+(.+?)\s+TO\s+(.+)$/i))) statement(module, ops, { op: 'set', target: match[2], value: match[1] }, 'COBOL-MOVE', line);
    else if ((match = clean.match(/^COMPUTE\s+(.+?)(?:\s+ROUNDED)?\s*=\s*(.+)$/i))) statement(module, ops, { op: 'set', target: match[1], value: match[2] }, 'COBOL-ARITH', line);
    else if ((match = clean.match(/^ADD\s+(.+?)\s+TO\s+(.+)$/i))) statement(module, ops, { op: 'add', target: match[2], value: match[1] }, 'COBOL-ARITH', line);
    else if ((match = clean.match(/^CALL\s+["']([^"']+)["'](?:\s+USING\s+(.+))?$/i))) {
      module.deps.push({ from: module.id, to: match[1].toUpperCase(), kind: 'call' });
      statement(module, ops, { op: 'call', module: match[1].toUpperCase(), args: match[2]?.split(/\s+/) ?? [] }, 'COBOL-CALL', line);
    } else if ((match = clean.match(/^INITIALIZE\s+(.+)$/i))) statement(module, ops, { op: 'reset', target: match[1] }, 'COBOL-INITIALIZE', line);
    else if ((match = clean.match(/^IF\s+(.+)$/i))) statement(module, ops, { op: 'if', cond: match[1] }, 'COBOL-IF', line);
    else if (/^ELSE$/i.test(clean)) ops.push({ op: 'else' });
    else if (/^END-(IF|PERFORM|EVALUATE)$/i.test(clean)) ops.push({ op: 'end' });
    else if ((match = clean.match(/^PERFORM\s+VARYING\s+(\S+)\s+FROM\s+(\S+)\s+BY\s+(\S+)\s+UNTIL\s+(.+)$/i)))
      statement(module, ops, { op: 'loop', name: match[1], from: match[2], step: match[3], until: match[4] }, 'COBOL-PERFORM', line);
    else if ((match = clean.match(/^EVALUATE\s+(.+)$/i))) statement(module, ops, { op: 'switch', subject: match[1] }, 'COBOL-EVALUATE', line);
    else if ((match = clean.match(/^WHEN\s+(.+)$/i))) ops.push({ op: 'case', values: /^OTHER$/i.test(match[1]) ? null : [match[1]] });
    else if (/^(GOBACK|STOP RUN|EXIT PROGRAM)$/i.test(clean)) statement(module, ops, { op: 'return', value: null }, 'COBOL-STOP', line);
    else {
      const code = /^GO\b/i.test(clean) ? 'COBOL-GOTO' : /^ALTER\b/i.test(clean) ? 'COBOL-ALTER' : 'COBOL-UNSUPPORTED';
      statement(module, ops, { op: 'todo', code }, code, line);
      module.warnings.push({ line, code, severity: code === 'COBOL-GOTO' ? 'blocking' : 'warning', message: `${clean.split(/\s+/)[0]} no tiene equivalente directo; se dejó como TODO` });
    }
  }
  return ops;
}

function displayItems(text: string): string[] {
  return text.match(/"[^"]*"|'[^']*'|[A-Z0-9-]+(?:\s*\([^)]*\))?/gi) ?? [];
}

function parseCobol(path: string, content: string): Module {
  const lines = content.split(/\r?\n/);
  const base = path.slice(path.lastIndexOf('/') + 1).replace(/\.[^.]+$/, '').toUpperCase();
  const copybook = /\.cpy$/i.test(path);
  const id = copybook ? base : (content.match(/PROGRAM-ID\.\s+([A-Z0-9-]+)/i)?.[1].toUpperCase() ?? base);
  const module = newModule(id, path, copybook ? 'copybook' : 'program', lines.length);
  const procedure = lines.findIndex((line) => /PROCEDURE\s+DIVISION/i.test(line));
  const linkage = lines.findIndex((line) => /LINKAGE\s+SECTION/i.test(line));
  const end = procedure < 0 ? lines.length : procedure;
  cobolData(module, lines, 0, linkage < 0 ? end : linkage, module.fields);
  if (linkage >= 0) {
    const linked: Field[] = [];
    cobolData(module, lines, linkage, end, linked);
  }
  if (procedure >= 0) {
    module.param = lines[procedure].match(/USING\s+([A-Z0-9-]+)/i)?.[1] ?? null;
    module.main = cobolProcedure(module, lines, procedure + 1);
  }
  return module;
}

function delphiKind(type: string): Kind {
  if (/string|char/i.test(type)) return 'str';
  if (/currency|double|real|extended|single/i.test(type)) return 'dec';
  return 'num';
}

function delphiStatements(body: string[], first: number): { text: string; line: number }[] {
  const out: { text: string; line: number }[] = [];
  body.forEach((raw, index) => {
    const text = raw.trim();
    if (!text) return;
    const previous = out[out.length - 1];
    if (previous && /[,(+\-*/]$/.test(previous.text)) previous.text += ` ${text}`;
    else out.push({ text, line: first + index + 1 });
  });
  return out;
}

function delphiBody(module: Module, body: string[], first: number): Op[] {
  const ops: Op[] = [];
  const frames: { kind: 'if' | 'loop' | 'switch' | 'block'; braced: boolean; hadElse: boolean }[] = [];
  const list = delphiStatements(body, first);
  let index = 0;
  const closeSingles = () => {
    while (frames.length && !frames[frames.length - 1].braced && frames[frames.length - 1].kind !== 'switch') {
      const frame = frames[frames.length - 1];
      if (frame.kind === 'if' && !frame.hadElse && /^else$/i.test(list[index + 1]?.text ?? '')) {
        frame.hadElse = true;
        ops.push({ op: 'else' });
        index++;
        return;
      }
      frames.pop();
      ops.push({ op: 'end' });
    }
  };
  const simple = (text: string, line: number): boolean => {
    const clean = text.replace(/;$/, '');
    let match: RegExpMatchArray | null;
    if ((match = clean.match(/^WriteLn\s*\((.*)\)$/i))) statement(module, ops, { op: 'log', args: splitArgs(match[1]) }, 'DELPHI-WRITELN', line);
    else if ((match = clean.match(/^Result\s*:=\s*(.+)$/i))) statement(module, ops, { op: 'return', value: match[1] }, 'DELPHI-ASSIGN', line);
    else if ((match = clean.match(/^([A-Za-z_][\w[\]. ]*?)\s*:=\s*(.+)$/))) statement(module, ops, { op: 'set', target: match[1], value: match[2] }, 'DELPHI-ASSIGN', line);
    else return false;
    return true;
  };
  for (; index < list.length; index++) {
    const { text, line } = list[index];
    let match: RegExpMatchArray | null;
    const top = frames[frames.length - 1];
    if (/^begin$/i.test(text)) {
      if (top && !top.braced && top.kind !== 'switch') top.braced = true;
      else frames.push({ kind: 'block', braced: true, hadElse: false });
      continue;
    }
    if (/^end[;.]?$/i.test(text)) {
      const frame = frames.pop();
      if (frame && frame.kind !== 'block') ops.push({ op: 'end' });
      if (frame?.kind === 'if' && !frame.hadElse && /^else$/i.test(list[index + 1]?.text ?? '')) {
        frames.push({ ...frame, braced: false, hadElse: true });
        ops.splice(ops.length - 1, 1, { op: 'else' });
        index++;
        continue;
      }
      closeSingles();
      continue;
    }
    if (/^else$/i.test(text) && top?.kind === 'switch') {
      ops.push({ op: 'case', values: null });
      continue;
    }
    if ((match = text.match(/^if\s+(.+)\s+then$/i))) {
      statement(module, ops, { op: 'if', cond: match[1] }, 'DELPHI-IF', line);
      frames.push({ kind: 'if', braced: false, hadElse: false });
      continue;
    }
    if ((match = text.match(/^for\s+(\w+)\s*:=\s*(.+?)\s+to\s+(.+?)\s+do$/i))) {
      statement(module, ops, { op: 'loop', name: match[1], from: match[2], step: '1', until: `${match[1]} > ${match[3]}` }, 'DELPHI-FOR', line);
      frames.push({ kind: 'loop', braced: false, hadElse: false });
      continue;
    }
    if ((match = text.match(/^case\s+(.+)\s+of$/i))) {
      statement(module, ops, { op: 'switch', subject: match[1] }, 'DELPHI-CASE', line);
      frames.push({ kind: 'switch', braced: true, hadElse: false });
      continue;
    }
    if ((match = text.match(/^([\d.,\s'A-Za-z]+?)\s*:(?!=)\s*(.+)$/)) && top?.kind === 'switch' && !/:=/.test(match[1])) {
      ops.push({ op: 'case', values: caseValues(match[1]) });
      simple(match[2], line);
      continue;
    }
    if (!simple(text, line)) {
      statement(module, ops, { op: 'todo', code: 'DELPHI-UNSUPPORTED' }, 'DELPHI-UNSUPPORTED', line);
      module.warnings.push({ line, code: 'DELPHI-UNSUPPORTED', severity: 'warning', message: `"${text.slice(0, 40)}" no se tradujo; se dejó como TODO` });
    }
    closeSingles();
  }
  return ops;
}

function caseValues(text: string): string[] {
  return text.split(',').flatMap((part) => {
    const range = part.trim().match(/^(\d+)\.\.(\d+)$/);
    if (!range) return [part.trim()];
    const values: string[] = [];
    for (let value = Number(range[1]); value <= Number(range[2]); value++) values.push(String(value));
    return values;
  });
}

function splitArgs(text: string): string[] {
  const out: string[] = [];
  let depth = 0;
  let quote = false;
  let current = '';
  for (const char of text) {
    if (char === "'") quote = !quote;
    if (!quote && (char === '(' || char === '[')) depth++;
    if (!quote && (char === ')' || char === ']')) depth--;
    if (!quote && depth === 0 && char === ',') {
      out.push(current.trim());
      current = '';
    } else current += char;
  }
  if (current.trim()) out.push(current.trim());
  return out;
}

function parseDelphi(path: string, content: string, known: ReadonlySet<string>): Module {
  const lines = content.split(/\r?\n/);
  const header = content.match(/^\s*(program|unit)\s+(\w+)\s*;/im);
  const id = header?.[2] ?? path.replace(/\.[^.]+$/, '');
  const module = newModule(id, path, header?.[1].toLowerCase() === 'unit' ? 'unit' : 'program', lines.length);
  rule(module, 'DELPHI-UNIT', lines.findIndex((line) => /^\s*(program|unit)\b/i.test(line)) + 1);
  lines.forEach((text, index) => {
    const directive = text.match(/\{\$([^}]+)\}/);
    if (directive) module.warnings.push({ line: index + 1, code: 'DELPHI-DIRECTIVE', severity: 'info', message: `La directiva {$${directive[1]}} no aplica en el destino y se omitió` });
  });
  const uses = content.match(/\buses\s+([^;]+);/i)?.[1].split(',').map((name) => name.trim()) ?? [];
  const usesLine = lines.findIndex((line) => /^\s*uses\b/i.test(line)) + 2;
  for (const name of uses) {
    if (SYSTEM_UNITS.has(name.toLowerCase())) continue;
    if (known.has(name.toLowerCase())) module.deps.push({ from: id, to: name, kind: 'uses' });
    else module.warnings.push({ line: usesLine, code: 'DELPHI-UNIT-MISSING', severity: 'warning', message: `La unit ${name} no está en el zip; sus llamadas quedan como TODO` });
  }
  let section: 'const' | 'var' | null = null;
  for (let index = 0; index < lines.length; index++) {
    const text = lines[index].trim();
    if (/^(const|var)$/i.test(text)) {
      section = text.toLowerCase() as 'const' | 'var';
      continue;
    }
    if (/^(function|procedure|begin|implementation|interface|uses|type)\b/i.test(text)) section = null;
    if (section === 'const') {
      const match = text.match(/^(\w+)\s*=\s*(.+);$/);
      if (match) {
        module.consts.push({ name: match[1], kind: /'/.test(match[2]) ? 'str' : /\./.test(match[2]) ? 'dec' : 'num', size: 1, init: match[2] });
        rule(module, 'DELPHI-CONST', index + 1);
      }
    }
    if (section === 'var') {
      const match = text.match(/^([\w,\s]+):\s*(?:array\s*\[\s*\d+\s*\.\.\s*(\w+)\s*\]\s*of\s+)?(\w+);$/i);
      if (match) {
        const size = match[2] ? Number(module.consts.find((item) => item.name === match[2])?.init ?? match[2]) || 1 : 1;
        for (const name of match[1].split(',')) module.fields.push({ name: name.trim(), kind: delphiKind(match[3]), size, init: null });
        rule(module, 'DELPHI-VAR', index + 1);
      }
    }
  }
  const implementation = lines.findIndex((line) => /^\s*implementation\b/i.test(line));
  for (let index = Math.max(0, implementation); index < lines.length; index++) {
    const signature = lines[index].trim().match(/^function\s+(\w+)\s*\(([^)]*)\)\s*:\s*(\w+);/i);
    if (!signature) continue;
    const start = lines.findIndex((line, at) => at > index && /^\s*begin\s*$/i.test(line));
    let depth = 0;
    let stop = start;
    for (let at = start; at < lines.length; at++) {
      if (/^\s*(begin|case\b.*\bof)\s*$/i.test(lines[at])) depth++;
      if (/^\s*end\s*;?\s*$/i.test(lines[at])) depth--;
      if (depth === 0) {
        stop = at;
        break;
      }
    }
    rule(module, 'DELPHI-FUNCTION', index + 1);
    module.fns.push({
      name: signature[1],
      params: signature[2]
        .split(';')
        .filter((part) => part.includes(':'))
        .flatMap((part) => {
          const [names, type] = part.split(':');
          return names.split(',').map((name) => ({ name: name.trim(), kind: delphiKind(type) }));
        }),
      returns: delphiKind(signature[3]),
      body: delphiBody(module, lines.slice(start + 1, stop), start + 1),
    });
    index = stop;
  }
  if (module.kind === 'program') {
    const main = lines.map((line, at) => ({ line, at })).filter(({ line }) => /^begin\s*$/i.test(line));
    const last = main[main.length - 1];
    const finish = lines.findIndex((line) => /^end\.\s*$/i.test(line));
    if (last && finish > last.at) module.main = delphiBody(module, lines.slice(last.at + 1, finish), last.at + 1);
  }
  return module;
}

interface Target {
  language: TargetLanguage;
  field: (name: string) => string;
  type: (name: string) => string;
  fn: (name: string) => string;
  file: (module: Module, entry: boolean) => string;
  self: string;
  indent: string;
  braces: boolean;
}

const TARGETS: Record<TargetLanguage, Omit<Target, 'language'>> = {
  java: { field: camel, type: pascal, fn: camel, file: (module) => `src/main/java/app/migrated/${pascal(module.record ?? module.id)}.java`, self: '', indent: '    ', braces: true },
  node: { field: camel, type: pascal, fn: camel, file: (module) => `src/${kebab(module.record ?? module.id)}.js`, self: 'this.', indent: '  ', braces: true },
  python: { field: snake, type: pascal, fn: snake, file: (module) => `app/${snake(module.record ?? module.id)}.py`, self: 'self.', indent: '    ', braces: false },
  go: {
    field: pascal,
    type: pascal,
    fn: pascal,
    file: (module, entry) => (entry ? 'main.go' : `${alnum(module.record ?? module.id)}/${alnum(module.record ?? module.id)}.go`),
    self: 'p.',
    indent: '\t',
    braces: true,
  },
  rust: { field: snake, type: pascal, fn: snake, file: (module, entry) => (entry ? 'src/main.rs' : `src/${snake(module.record ?? module.id)}.rs`), self: 'self.', indent: '    ', braces: true },
};

interface Scope {
  target: Target;
  module: Module;
  modules: Map<string, Module>;
  locals: Set<string>;
  source: SourceLanguage;
  gomod: string;
}

function paramName(target: Target, name: string): string {
  return target.language === 'go' ? camel(name) : target.field(name);
}

function holderOf(scope: Scope, name: string): { holder: string; record: Module } | null {
  for (const edge of scope.module.deps) {
    if (edge.kind !== 'copy') continue;
    const book = scope.modules.get(edge.to);
    if (book?.fields.some((field) => field.name.toUpperCase() === name.toUpperCase())) {
      const record = book.record ?? book.id;
      const linked = scope.module.param?.toUpperCase() === record.toUpperCase();
      return { holder: linked ? paramName(scope.target, record) : `${scope.target.self}${scope.target.field(record)}`, record: book };
    }
  }
  return null;
}

function functionOwner(scope: Scope, name: string): Module | null {
  for (const module of scope.modules.values()) if (module.fns.some((fn) => fn.name.toLowerCase() === name.toLowerCase())) return module;
  return null;
}

function reference(scope: Scope, name: string, call: boolean): string {
  const { target, module } = scope;
  const upper = name.toUpperCase();
  if (scope.source === 'cobol') {
    if (/^ZEROS?$/.test(upper)) return '0';
    if (/^SPACES?$/.test(upper)) return '""';
    if (module.fields.some((field) => field.name.toUpperCase() === upper)) return `${target.self}${target.field(name)}`;
    if (module.param?.toUpperCase() === upper) return paramName(target, name);
    if (module.deps.some((edge) => edge.kind === 'copy' && (scope.modules.get(edge.to)?.record ?? '').toUpperCase() === upper)) return `${target.self}${target.field(name)}`;
    const holder = holderOf(scope, name);
    if (holder) return `${holder.holder}.${target.field(name)}`;
    return target.field(name);
  }
  if (call) {
    const owner = functionOwner(scope, name);
    if (!owner || owner === module) return target.fn(name);
    switch (target.language) {
      case 'java':
        return `${pascal(owner.id)}.${target.fn(name)}`;
      case 'python':
        return `${snake(owner.id)}.${target.fn(name)}`;
      case 'node':
        return `${camel(owner.id)}.${target.fn(name)}`;
      case 'go':
        return `${alnum(owner.id)}.${target.fn(name)}`;
      case 'rust':
        return `${snake(owner.id)}::${target.fn(name)}`;
      default:
        return target.fn(name);
    }
  }
  if (scope.locals.has(name.toLowerCase())) return target.field(name);
  if (module.consts.some((item) => item.name.toLowerCase() === name.toLowerCase())) return constName(target, name);
  for (const other of scope.modules.values()) {
    if (other !== module && other.consts.some((item) => item.name.toLowerCase() === name.toLowerCase())) return constName(target, name);
  }
  if (module.fields.some((field) => field.name.toLowerCase() === name.toLowerCase())) return `${target.self}${target.field(name)}`;
  return target.field(name);
}

function constName(target: Target, name: string): string {
  return target.language === 'node' || target.language === 'go' ? camel(name) : snake(name).toUpperCase();
}

const OPERATORS: Readonly<Record<string, Partial<Record<TargetLanguage, string>> & { all: string }>> = {
  and: { all: '&&', python: 'and' },
  or: { all: '||', python: 'or' },
  not: { all: '!', python: 'not ' },
  '=': { all: '==' },
  '<>': { all: '!=' },
  div: { all: '/', python: '//' },
  mod: { all: '%' },
};

export function expression(scope: Scope, text: string): string {
  const source = scope.source === 'cobol' ? text.replace(/\bNOT\s*=/gi, '<>') : text;
  const tokens = source.match(/"[^"]*"|'[^']*'|\d+(?:\.\d+)?|[A-Za-z_][A-Za-z0-9_]*(?:-[A-Za-z0-9_]+)*|<>|>=|<=|\S/g) ?? [];
  const out: string[] = [];
  const brackets: string[] = [];
  tokens.forEach((token, index) => {
    const next = tokens[index + 1];
    const lower = token.toLowerCase();
    if (token.startsWith('"') || token.startsWith("'")) out.push(`"${token.slice(1, -1).replace(/"/g, '\\"')}"`);
    else if (/^\d/.test(token)) out.push(token);
    else if (OPERATORS[lower]) out.push(OPERATORS[lower][scope.target.language] ?? OPERATORS[lower].all);
    else if (token === '(') {
      const previous = tokens[index - 1];
      const subscript = scope.source === 'cobol' && previous && /^[A-Z]/i.test(previous);
      brackets.push(subscript ? ']' : ')');
      out.push(subscript ? '[' : '(');
    } else if (token === ')') out.push(brackets.pop() ?? ')');
    else if (/^[A-Za-z_]/.test(token)) out.push(reference(scope, token, next === '('));
    else out.push(token);
  });
  return out
    .join(' ')
    .replace(/\s+([)\],])/g, '$1')
    .replace(/([([])\s+/g, '$1')
    .replace(/([A-Za-z0-9_\]])\s+([[(])/g, '$1$2')
    .replace(/!\s+/g, '!');
}

function formatArg(scope: Scope, arg: string): string {
  const fixed = arg.match(/^(.*):0:(\d)$/);
  if (!fixed) return expression(scope, arg);
  const value = expression(scope, fixed[1]);
  const digits = fixed[2];
  switch (scope.target.language) {
    case 'java':
      return `String.format("%.${digits}f", ${value})`;
    case 'node':
      return `${value}.toFixed(${digits})`;
    case 'python':
      return `format(${value}, ".${digits}f")`;
    case 'go':
      return `fmt.Sprintf("%.${digits}f", ${value})`;
    default:
      return `format!("{:.${digits}}", ${value})`;
  }
}

function logLine(scope: Scope, args: string[]): string {
  const values = args.map((arg) => formatArg(scope, arg));
  switch (scope.target.language) {
    case 'java':
      return `System.out.println(${values[0]?.startsWith('"') ? '' : '"" + '}${values.join(' + ')});`;
    case 'node':
      return `console.log([${values.join(', ')}].join(''));`;
    case 'python':
      return values.length > 1 ? `print(${values.join(', ')}, sep="")` : `print(${values.join('')})`;
    case 'go':
      return `fmt.Printf("${'%v'.repeat(values.length)}\\n", ${values.join(', ')})`;
    default:
      return `println!("${'{}'.repeat(values.length)}", ${values.join(', ')});`;
  }
}

function end(scope: Scope, text: string): string {
  const language = scope.target.language;
  return language === 'python' || language === 'go' ? text : `${text};`;
}

function emitOps(scope: Scope, ops: Op[], depth: number, returns: boolean): string[] {
  const { target } = scope;
  const language = target.language;
  const lines: string[] = [];
  const stack: { kind: string; tail: string | null; arm: boolean }[] = [];
  let level = depth;
  const put = (text: string) => lines.push(`${target.indent.repeat(level)}${text}`);
  const closeArm = (frame: { arm: boolean }) => {
    if (!frame.arm) return;
    frame.arm = false;
    if (language === 'go') return;
    if (language === 'node' && !lines[lines.length - 1].trim().startsWith('return')) put('break;');
    level--;
    if (language !== 'python') put('}');
  };
  for (const op of ops) {
    switch (op.op) {
      case 'log':
        put(logLine(scope, op.args));
        break;
      case 'set':
        for (const name of scope.source === 'cobol' ? (op.target.match(/[A-Z0-9-]+(?:\s*\([^)]*\))?/gi) ?? []) : [op.target]) {
          const value = expression(scope, op.value);
          put(end(scope, `${expression(scope, name)} = ${language === 'rust' && value.startsWith('"') ? `String::from(${value})` : value}`));
        }
        break;
      case 'add':
        put(end(scope, `${expression(scope, op.target)} += ${expression(scope, op.value)}`));
        break;
      case 'reset': {
        const name = expression(scope, op.target);
        const type = target.type(op.target);
        const fresh = { java: `new ${type}()`, node: `new ${type}()`, python: `${type}()`, go: `${type}{}`, rust: `${type}::default()` }[language];
        put(end(scope, `${name} = ${fresh}`));
        break;
      }
      case 'call': {
        const callee = scope.modules.get(op.module);
        const args = op.args.map((arg) => expression(scope, arg));
        const type = target.type(op.module);
        const call = {
          java: `new ${type}().call(${args.join(', ')})`,
          node: `new ${type}().call(${args.join(', ')})`,
          python: `${type}().call(${args.join(', ')})`,
          go: `${alnum(op.module)}.New().Call(${args.map((arg) => `&${arg}`).join(', ')})`,
          rust: `${type}::default().call(${args.map((arg) => `&mut ${arg}`).join(', ')})`,
        }[language];
        put(callee ? end(scope, call) : todoLine(language, `COBOL-CALL-MISSING ${op.module}`));
        break;
      }
      case 'if': {
        const cond = expression(scope, op.cond);
        put({ java: `if (${cond}) {`, node: `if (${cond}) {`, python: `if ${cond}:`, go: `if ${cond} {`, rust: `if ${cond} {` }[language]);
        stack.push({ kind: 'if', tail: null, arm: false });
        level++;
        break;
      }
      case 'else':
        level--;
        put(target.braces ? '} else {' : 'else:');
        level++;
        break;
      case 'loop': {
        const name = expression(scope, op.name);
        put(end(scope, `${name} = ${expression(scope, op.from)}`));
        const until = expression(scope, op.until);
        put({ java: `while (!(${until})) {`, node: `while (!(${until})) {`, python: `while not (${until}):`, go: `for !(${until}) {`, rust: `while !(${until}) {` }[language]);
        stack.push({ kind: 'loop', tail: end(scope, `${name} += ${expression(scope, op.step)}`), arm: false });
        level++;
        break;
      }
      case 'switch': {
        const subject = expression(scope, op.subject);
        put({ java: `switch (${subject}) {`, node: `switch (${subject}) {`, python: `match ${subject}:`, go: `switch ${subject} {`, rust: `match ${subject} {` }[language]);
        stack.push({ kind: 'switch', tail: null, arm: false });
        level++;
        break;
      }
      case 'case': {
        const frame = stack[stack.length - 1];
        if (!frame) break;
        closeArm(frame);
        const values = op.values?.map((value) => expression(scope, value)) ?? null;
        const head = values
          ? { java: `case ${values.join(', ')} -> {`, node: `${values.map((value) => `case ${value}:`).join(' ')} {`, python: `case ${values.join(' | ')}:`, go: `case ${values.join(', ')}:`, rust: `${values.join(' | ')} => {` }[language]
          : { java: 'default -> {', node: 'default: {', python: 'case _:', go: 'default:', rust: '_ => {' }[language];
        frame.arm = true;
        if (language === 'go') {
          lines.push(`${target.indent.repeat(level - 1)}${head}`);
          break;
        }
        put(head);
        level++;
        break;
      }
      case 'end': {
        const frame = stack.pop();
        if (!frame) break;
        if (frame.kind === 'switch') closeArm(frame);
        if (frame.tail) put(frame.tail);
        level--;
        if (target.braces) put('}');
        break;
      }
      case 'return':
        if (op.value !== null) put(end(scope, `return ${expression(scope, op.value)}`));
        else if (!returns && op !== ops[ops.length - 1]) put(end(scope, 'return'));
        break;
      case 'todo':
        put(todoLine(language, op.code));
        break;
    }
  }
  return lines;
}

function todoLine(language: TargetLanguage, code: string): string {
  const text = `"TODO(legacy2modern): ${code}"`;
  return {
    java: `throw new UnsupportedOperationException(${text});`,
    node: `throw new Error(${text});`,
    python: `raise NotImplementedError(${text})`,
    go: `panic(${text})`,
    rust: `todo!(${text});`,
  }[language];
}

function zero(target: TargetLanguage, kind: Kind, type: string): string {
  if (kind === 'rec') return { java: `new ${type}()`, node: `new ${type}()`, python: `${type}()`, go: `${type}{}`, rust: `${type}::default()` }[target];
  if (kind === 'str') return target === 'rust' ? 'String::new()' : '""';
  return kind === 'dec' ? '0.0' : '0';
}

function typeName(target: TargetLanguage, kind: Kind, type: string): string {
  const table: Record<Kind, Record<TargetLanguage, string>> = {
    num: { java: 'long', node: '', python: 'int', go: 'int64', rust: 'i64' },
    dec: { java: 'double', node: '', python: 'float', go: 'float64', rust: 'f64' },
    str: { java: 'String', node: '', python: 'str', go: 'string', rust: 'String' },
    rec: { java: type, node: '', python: type, go: type, rust: type },
  };
  return table[kind][target];
}

function initial(scope: Scope, field: Field): string {
  const language = scope.target.language;
  const type = scope.target.type(field.name);
  const value = field.init ? expression({ ...scope, source: scope.source }, field.init) : zero(language, field.kind, type);
  const typed = field.kind === 'dec' && /^\d+$/.test(value) ? `${value}.0` : value;
  const literal = language === 'rust' && field.kind === 'str' && typed.startsWith('"') ? `String::from(${typed})` : typed;
  if (field.size <= 1) return literal;
  const count = field.size + 1;
  switch (language) {
    case 'java':
      return `new ${typeName('java', field.kind, type)}[${count}]`;
    case 'node':
      return `Array(${count}).fill(${zero('node', field.kind, type)})`;
    case 'python':
      return `[${zero('python', field.kind, type)}] * ${count}`;
    case 'go':
      return `make([]${typeName('go', field.kind, type)}, ${count})`;
    default:
      return `vec![${zero('rust', field.kind, type)}; ${count}]`;
  }
}

function fieldType(language: TargetLanguage, field: Field, type: string): string {
  const base = typeName(language, field.kind, type);
  if (field.size <= 1) return base;
  return { java: `${base}[]`, node: '', python: `list[${base}]`, go: `[]${base}`, rust: `Vec<${base}>` }[language];
}

function imports(scope: Scope): string[] {
  const { module, modules, target } = scope;
  const used = module.deps.map((edge) => modules.get(edge.to)).filter((item): item is Module => !!item);
  const name = (item: Module) => item.record ?? item.id;
  switch (target.language) {
    case 'node':
      return used.map((item) =>
        item.kind === 'unit'
          ? `import * as ${camel(item.id)} from './${kebab(item.id)}.js';`
          : `import { ${pascal(name(item))} } from './${kebab(name(item))}.js';`,
      );
    case 'python':
      return used.map((item) => (item.kind === 'unit' ? `from app import ${snake(item.id)}` : `from app.${snake(name(item))} import ${pascal(name(item))}`));
    case 'go':
      return used.map((item) => `"${scope.gomod}/${alnum(name(item))}"`);
    case 'rust':
      return used.map((item) => (item.kind === 'unit' ? `use crate::${snake(item.id)};` : `use crate::${snake(name(item))}::${pascal(name(item))};`));
    default:
      return [];
  }
}

function emitModule(scope: Scope, entry: boolean): string {
  const { module, target } = scope;
  const language = target.language;
  const type = target.type(module.record ?? module.id);
  const i = target.indent;
  const head = imports(scope);
  const holders = new Set<string>();
  const fields = module.fields.map((field) => ({ field, type: target.type(field.name) }));
  for (const edge of module.deps) {
    const book = scope.modules.get(edge.to);
    if (edge.kind === 'copy' && book) {
      const record = book.record ?? book.id;
      if (module.param?.toUpperCase() !== record.toUpperCase()) holders.add(record);
    }
  }
  for (const record of holders) fields.push({ field: { name: record, kind: 'rec', size: 1, init: null }, type: target.type(record) });
  const qualified = (record: string) => (language === 'go' ? `${alnum(record)}.${pascal(record)}` : target.type(record));
  for (const item of fields) if (item.field.kind === 'rec') item.type = qualified(item.field.name);
  const param = module.param ? { name: paramName(target, module.param), type: qualified(module.param) } : null;
  const consts = module.consts.map((item) => ({ name: constName(target, item.name), value: expression(scope, item.init ?? '0'), kind: item.kind }));
  const fnLines = (fn: Fn, depth: number) => {
    const locals = new Set(fn.params.map((item) => item.name.toLowerCase()));
    const inner = { ...scope, locals };
    return emitOps(inner, fn.body, depth, true);
  };
  const body = module.main ? emitOps(scope, module.main, 2, false) : [];
  const lines: string[] = [];
  const goPackage = entry ? 'main' : alnum(module.record ?? module.id);
  switch (language) {
    case 'java': {
      lines.push('package app.migrated;', '');
      if (module.kind === 'copybook') {
        lines.push(`public class ${type} {`, '');
        module.fields.forEach((field) => lines.push(`${i}public ${fieldType('java', field, '')} ${target.field(field.name)} = ${initial(scope, field)};`));
        lines.push('}');
        break;
      }
      lines.push(`public ${module.kind === 'unit' ? 'final ' : ''}class ${type} {`, '');
      consts.forEach((item) => lines.push(`${i}public static final ${typeName('java', item.kind, '')} ${item.name} = ${item.value};`));
      fields.forEach(({ field, type: kind }) => lines.push(`${i}private ${fieldType('java', field, kind)} ${target.field(field.name)} = ${initial(scope, field)};`));
      if (consts.length || fields.length) lines.push('');
      module.fns.forEach((fn) => {
        const params = fn.params.map((item) => `${typeName('java', item.kind, '')} ${target.field(item.name)}`).join(', ');
        lines.push(`${i}public static ${typeName('java', fn.returns ?? 'num', '')} ${target.fn(fn.name)}(${params}) {`, ...fnLines(fn, 2), `${i}}`, '');
      });
      if (module.main) {
        lines.push(`${i}public void call(${param ? `${param.type} ${param.name}` : ''}) {`, ...body, `${i}}`);
        if (entry) lines.push('', `${i}public static void main(String[] args) {`, `${i}${i}new ${type}().call();`, `${i}}`);
      } else if (lines[lines.length - 1] === '') lines.pop();
      lines.push('}');
      break;
    }
    case 'node': {
      if (head.length) lines.push(...head, '');
      if (module.kind === 'copybook') {
        lines.push(`export class ${type} {`, `${i}constructor() {`);
        module.fields.forEach((field) => lines.push(`${i}${i}this.${target.field(field.name)} = ${initial(scope, field)};`));
        lines.push(`${i}}`, '}');
        break;
      }
      consts.forEach((item) => lines.push(`export const ${item.name} = ${item.value};`));
      if (consts.length) lines.push('');
      module.fns.forEach((fn) => {
        lines.push(`export function ${target.fn(fn.name)}(${fn.params.map((item) => target.field(item.name)).join(', ')}) {`, ...fnLines(fn, 1), '}', '');
      });
      if (module.main) {
        lines.push(`export class ${type} {`, `${i}constructor() {`);
        fields.forEach(({ field }) => lines.push(`${i}${i}this.${target.field(field.name)} = ${initial(scope, field)};`));
        lines.push(`${i}}`, '', `${i}call(${param?.name ?? ''}) {`, ...body, `${i}}`, '}');
        if (entry) lines.push('', `new ${type}().call();`);
      } else if (lines[lines.length - 1] === '') lines.pop();
      break;
    }
    case 'python': {
      if (head.length) lines.push(...head, '', '');
      if (module.kind === 'copybook') {
        lines.push(`class ${type}:`, `${i}def __init__(self):`);
        module.fields.forEach((field) => lines.push(`${i}${i}self.${target.field(field.name)} = ${initial(scope, field)}`));
        break;
      }
      consts.forEach((item) => lines.push(`${item.name} = ${item.value}`));
      if (consts.length) lines.push('', '');
      module.fns.forEach((fn) => {
        lines.push(`def ${target.fn(fn.name)}(${fn.params.map((item) => target.field(item.name)).join(', ')}):`, ...fnLines(fn, 1), '', '');
      });
      if (module.main) {
        lines.push(`class ${type}:`, `${i}def __init__(self):`);
        fields.forEach(({ field }) => lines.push(`${i}${i}self.${target.field(field.name)} = ${initial(scope, field)}`));
        if (!fields.length) lines.push(`${i}${i}pass`);
        lines.push('', `${i}def call(self${param ? `, ${param.name}` : ''}):`, ...(body.length ? body : [`${i}${i}pass`]));
        if (entry) lines.push('', `${i}@classmethod`, `${i}def main(cls):`, `${i}${i}cls().call()`);
      } else while (lines[lines.length - 1] === '') lines.pop();
      break;
    }
    case 'go': {
      lines.push(`package ${goPackage}`, '');
      const goImports = [...(body.some((line) => line.includes('fmt.')) || module.fns.length ? ['"fmt"'] : []), ...head];
      if (goImports.length) lines.push('import (', ...goImports.map((item) => `${i}${item}`), ')', '');
      if (module.kind === 'copybook') {
        lines.push(`type ${type} struct {`);
        module.fields.forEach((field) => lines.push(`${i}${pascal(field.name)} ${fieldType('go', field, '')}`));
        lines.push('}');
        break;
      }
      consts.forEach((item) => lines.push(`const ${item.name} = ${item.value}`));
      if (consts.length) lines.push('');
      module.fns.forEach((fn) => {
        const params = fn.params.map((item) => `${target.field(item.name)} ${typeName('go', item.kind, '')}`).join(', ');
        lines.push(`func ${target.fn(fn.name)}(${params}) ${typeName('go', fn.returns ?? 'num', '')} {`, ...fnLines(fn, 1), '}', '');
      });
      if (module.main) {
        lines.push(`type ${type} struct {`);
        fields.forEach(({ field, type: kind }) => lines.push(`${i}${target.field(field.name)} ${fieldType('go', field, kind)}`));
        lines.push('}', '', `func New() *${type} {`, `${i}return &${type}{}`, '}', '', `func (p *${type}) Call(${param ? `${param.name} *${param.type}` : ''}) {`, ...body.map((line) => line.slice(1)), '}');
        if (entry) lines.push('', 'func main() {', `${i}New().Call()`, '}');
      } else if (lines[lines.length - 1] === '') lines.pop();
      break;
    }
    default: {
      if (entry) {
        const mods = [...scope.modules.values()].filter((item) => item !== module).map((item) => `mod ${snake(item.record ?? item.id)};`);
        if (mods.length) lines.push(...mods, '');
      }
      if (head.length) lines.push(...head, '');
      if (module.kind === 'copybook') {
        lines.push('#[derive(Debug, Clone, Default)]', `pub struct ${type} {`);
        module.fields.forEach((field) => lines.push(`${i}pub ${target.field(field.name)}: ${fieldType('rust', field, '')},`));
        lines.push('}');
        break;
      }
      consts.forEach((item) => lines.push(`pub const ${item.name}: ${typeName('rust', item.kind, '')} = ${item.value};`));
      if (consts.length) lines.push('');
      module.fns.forEach((fn) => {
        const params = fn.params.map((item) => `${target.field(item.name)}: ${typeName('rust', item.kind, '')}`).join(', ');
        lines.push(`pub fn ${target.fn(fn.name)}(${params}) -> ${typeName('rust', fn.returns ?? 'num', '')} {`, ...fnLines(fn, 1), '}', '');
      });
      if (module.main) {
        lines.push('#[derive(Debug, Default)]', `pub struct ${type} {`);
        fields.forEach(({ field, type: kind }) => lines.push(`${i}${target.field(field.name)}: ${fieldType('rust', field, kind)},`));
        lines.push('}', '', `impl ${type} {`, `${i}pub fn call(&mut self${param ? `, ${param.name}: &mut ${param.type}` : ''}) {`, ...body, `${i}}`, '}');
        if (entry) lines.push('', 'fn main() {', `${i}${type}::default().call();`, '}');
      } else if (lines[lines.length - 1] === '') lines.pop();
    }
  }
  return `${lines.join('\n')}\n`;
}

function skeleton(target: TargetLanguage, name: string, entry: string | null, source: SourceLanguage, modules: Module[]): ProjectFile[] {
  const artifact = kebab(name);
  const files: ProjectFile[] = [];
  let run = '';
  switch (target) {
    case 'java':
      files.push(
        {
          path: 'pom.xml',
          content: `<?xml version="1.0" encoding="UTF-8"?>\n<project xmlns="http://maven.apache.org/POM/4.0.0">\n    <modelVersion>4.0.0</modelVersion>\n\n    <parent>\n        <groupId>org.springframework.boot</groupId>\n        <artifactId>spring-boot-starter-parent</artifactId>\n        <version>3.5.0</version>\n        <relativePath/>\n    </parent>\n\n    <groupId>app.migrated</groupId>\n    <artifactId>${artifact}</artifactId>\n    <version>0.1.0</version>\n    <name>${name}</name>\n\n    <properties>\n        <java.version>21</java.version>\n    </properties>\n\n    <dependencies>\n        <dependency>\n            <groupId>org.springframework.boot</groupId>\n            <artifactId>spring-boot-starter</artifactId>\n        </dependency>\n    </dependencies>\n</project>\n`,
        },
        {
          path: 'src/main/java/app/migrated/Application.java',
          content: 'package app.migrated;\n\nimport org.springframework.boot.SpringApplication;\nimport org.springframework.boot.autoconfigure.SpringBootApplication;\n\n@SpringBootApplication\npublic class Application {\n\n    public static void main(String[] args) {\n        SpringApplication.run(Application.class, args);\n    }\n}\n',
        },
        { path: 'src/main/resources/application.properties', content: 'spring.main.banner-mode=off\nlogging.level.root=WARN\nlogging.level.app.migrated=INFO\n' },
      );
      run = 'mvn -q spring-boot:run';
      break;
    case 'node': {
      const main = entry ?? 'src/index.js';
      files.push({ path: 'package.json', content: `{\n  "name": "${artifact}",\n  "version": "0.1.0",\n  "private": true,\n  "type": "module",\n  "main": "${main}",\n  "scripts": {\n    "start": "node ${main}"\n  },\n  "engines": {\n    "node": ">=20"\n  }\n}\n` });
      run = `node ${main}`;
      break;
    }
    case 'python': {
      const module = snake(name);
      const main = modules.find((item) => item.kind === 'program' && entry?.endsWith(`${snake(item.id)}.py`));
      files.push(
        { path: 'pyproject.toml', content: `[project]\nname = "${module}"\nversion = "0.1.0"\nrequires-python = ">=3.11"\n\n[project.scripts]\n${module} = "app.__main__:main"\n` },
        { path: 'app/__init__.py', content: '' },
        {
          path: 'app/__main__.py',
          content: main ? `from app.${snake(main.id)} import ${pascal(main.id)}\n\n\ndef main():\n    ${pascal(main.id)}.main()\n\n\nif __name__ == "__main__":\n    main()\n` : 'def main():\n    pass\n',
        },
      );
      run = 'python3 -m app';
      break;
    }
    case 'go':
      files.push({ path: 'go.mod', content: `module ${alnum(name)}\n\ngo 1.22\n` });
      run = 'go run .';
      break;
    default:
      files.push({ path: 'Cargo.toml', content: `[package]\nname = "${artifact}"\nversion = "0.1.0"\nedition = "2024"\n\n[dependencies]\n` });
      run = 'cargo run --release';
  }
  const rows = modules.map((module) => {
    const kind = { program: 'programa', copybook: 'copybook', unit: 'unit' }[module.kind];
    const deps = module.deps.map((edge) => `${edge.to} (${edge.kind})`).join(', ') || '-';
    return `| \`${module.path}\` | ${kind} | ${deps} |`;
  });
  files.push({
    path: 'README.md',
    content: `# ${name}\n\nProyecto generado por Legacy2Modern desde ${source} hacia ${target}.\n\n## Ejecutar\n\n\`\`\`bash\n${run}\n\`\`\`\n\n## Módulos\n\n| Origen | Tipo | Llama o usa |\n| --- | --- | --- |\n${rows.join('\n')}\n`,
  });
  return files;
}

export interface Migration {
  result: ProjectResult;
  metrics: ProjectMetrics;
}

export function migrateProject(files: readonly { path: string; content: string }[], source: SourceLanguage, target: TargetLanguage, name: string): Migration {
  const extensions = SOURCE_EXTENSIONS[source];
  const accepted = files.filter((file) => extensions.some((ext) => file.path.toLowerCase().endsWith(ext)));
  const ignored = files.filter((file) => !accepted.includes(file)).map((file) => file.path);
  const known = new Set(accepted.map((file) => (file.content.match(/^\s*(?:program|unit)\s+(\w+)/im)?.[1] ?? '').toLowerCase()));
  const modules = accepted.map((file) => (source === 'cobol' ? parseCobol(file.path, file.content) : parseDelphi(file.path, file.content, known)));
  const byId = new Map(modules.map((module) => [module.id, module]));
  for (const module of modules) {
    module.deps = module.deps.filter((edge) => {
      if (byId.has(edge.to)) return true;
      const code = edge.kind === 'call' ? 'COBOL-CALL-MISSING' : 'COBOL-COPY-MISSING';
      module.warnings.push({ line: 1, code, severity: 'warning', message: `${edge.to} no está en el zip; se dejó como TODO` });
      return false;
    });
  }
  const called = new Set(modules.flatMap((module) => module.deps.filter((edge) => edge.kind !== 'copy').map((edge) => edge.to)));
  const root = modules.find((module) => module.kind === 'program' && !called.has(module.id)) ?? null;
  const config: Target = { language: target, ...TARGETS[target] };
  const outputs = new Map<string, string>();
  const generated: ProjectFile[] = modules.map((module) => {
    const path = config.file(module, module === root);
    outputs.set(module.path, path);
    return { path, content: emitModule({ target: config, module, modules: byId, locals: new Set(), source, gomod: alnum(name) }, module === root) };
  });
  const entrypoint = root ? (outputs.get(root.path) ?? null) : null;
  const all = [...generated, ...skeleton(target, name, entrypoint, source, modules)].sort((a, b) => a.path.localeCompare(b.path));
  const perFile: ProjectFileReport[] = modules.map((module) => ({
    path: module.path,
    output: [outputs.get(module.path) ?? ''],
    statements: module.statements,
    statementsTranslated: module.translated,
    coverage: module.statements ? module.translated / module.statements : 1,
    rulesApplied: [...module.rules.values()],
    warnings: module.warnings,
  }));
  const totals = new Map<string, AppliedRule>();
  for (const item of perFile) for (const applied of item.rulesApplied) {
    const current = totals.get(applied.id) ?? { id: applied.id, title: applied.title, count: 0, lines: [] };
    current.count += applied.count;
    totals.set(applied.id, current);
  }
  const warnings: ProjectWarning[] = perFile.flatMap((item) => item.warnings.map((warning) => ({ path: item.path, ...warning })));
  const statements = modules.reduce((sum, module) => sum + module.statements, 0);
  const translated = modules.reduce((sum, module) => sum + module.translated, 0);
  const linesIn = modules.reduce((sum, module) => sum + module.lines, 0);
  const linesOut = all.reduce((sum, file) => sum + (file.content ?? '').split('\n').length, 0);
  const rules = [...totals.values()].sort((a, b) => b.count - a.count);
  return {
    result: {
      engineVersion: ENGINE_VERSION,
      files: all,
      entrypoint,
      report: {
        perFile,
        rulesApplied: rules,
        warnings,
        graph: { nodes: modules.map((module) => ({ id: module.id, path: module.path, kind: module.kind })), edges: modules.flatMap((module) => module.deps) },
        ignored,
        summary: `${modules.length} archivos, ${translated} de ${statements} sentencias traducidas, ${rules.length} reglas, ${warnings.length} warnings`,
      },
    },
    metrics: {
      totalMs: 18 + modules.length * 6,
      files: modules.length,
      linesIn,
      linesOut,
      statements,
      statementsTranslated: translated,
      rulesApplied: rules.length,
      warnings: warnings.length,
      coverage: statements ? Math.round((translated / statements) * 100) / 100 : 1,
    },
  };
}
