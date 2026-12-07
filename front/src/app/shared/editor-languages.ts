import { go } from '@codemirror/lang-go';
import { java } from '@codemirror/lang-java';
import { javascript } from '@codemirror/lang-javascript';
import { python } from '@codemirror/lang-python';
import { rust } from '@codemirror/lang-rust';
import { StreamLanguage } from '@codemirror/language';
import { cobol } from '@codemirror/legacy-modes/mode/cobol';
import { pascal } from '@codemirror/legacy-modes/mode/pascal';
import type { Extension } from '@codemirror/state';
import type { SourceLanguage, TargetLanguage } from '../core/models';

export type EditorLanguage = SourceLanguage | TargetLanguage | 'text';

const cobolLanguage = StreamLanguage.define(cobol);
const pascalLanguage = StreamLanguage.define(pascal);

export function languageExtension(language: EditorLanguage): Extension {
  switch (language) {
    case 'cobol':
      return cobolLanguage;
    case 'delphi':
      return pascalLanguage;
    case 'java':
      return java();
    case 'node':
      return javascript();
    case 'python':
      return python();
    case 'go':
      return go();
    case 'rust':
      return rust();
    default:
      return [];
  }
}

const EXTENSIONS: Readonly<Record<string, EditorLanguage>> = {
  java: 'java',
  js: 'node',
  mjs: 'node',
  cjs: 'node',
  ts: 'node',
  py: 'python',
  go: 'go',
  rs: 'rust',
  cbl: 'cobol',
  cob: 'cobol',
  cobol: 'cobol',
  cpy: 'cobol',
  pas: 'delphi',
  dpr: 'delphi',
  inc: 'delphi',
};

export function extensionOf(path: string): string {
  const name = path.slice(path.lastIndexOf('/') + 1);
  const dot = name.lastIndexOf('.');
  return dot > 0 ? name.slice(dot + 1).toLowerCase() : '';
}

export function languageForPath(path: string): EditorLanguage {
  return EXTENSIONS[extensionOf(path)] ?? 'text';
}
