import { MAX_CODE_BYTES, MAX_CODE_LINES, codeStats, formatBytes, validateRequest } from './validation';

describe('validation', () => {
  it('counts utf-8 bytes and lines', () => {
    expect(codeStats('')).toEqual({ bytes: 0, lines: 0 });
    expect(codeStats('ñ\nb\r\nc')).toEqual({ bytes: 7, lines: 3 });
  });

  it('accepts a normal program', () => {
    expect(validateRequest({ code: 'DISPLAY "HOLA".', fileName: 'HOLA.cbl' })).toEqual([]);
  });

  it('rejects empty code', () => {
    expect(validateRequest({ code: '   \n' })[0]).toContain('vacío');
  });

  it('rejects more than 64 KiB measured in utf-8', () => {
    const code = 'ñ'.repeat(MAX_CODE_BYTES / 2 + 1);
    expect(code.length).toBeLessThan(MAX_CODE_BYTES);
    expect(validateRequest({ code }).join(' ')).toContain('64 KiB');
  });

  it('rejects more than 5000 lines', () => {
    const code = Array.from({ length: MAX_CODE_LINES + 1 }, () => 'X').join('\n');
    expect(validateRequest({ code }).join(' ')).toContain(`${MAX_CODE_LINES + 1} líneas`);
  });

  it('validates the optional file name', () => {
    expect(validateRequest({ code: 'X', fileName: 'mal nombre.cbl' })).toHaveLength(1);
    expect(validateRequest({ code: 'X', fileName: `${'a'.repeat(101)}` })).toHaveLength(1);
    expect(validateRequest({ code: 'X', fileName: '' })).toEqual([]);
  });

  it('formats bytes', () => {
    expect(formatBytes(512)).toBe('512 B');
    expect(formatBytes(2048)).toBe('2.0 KiB');
  });

  it('rejects hidden control and bidi characters', () => {
    expect(validateRequest({ code: 'DISPLAY "A"\u202E' }).join()).toContain('caracteres invisibles');
    expect(validateRequest({ code: 'DISPLAY "A"\u0007' }).join()).toContain('caracteres invisibles');
    expect(validateRequest({ code: 'IF A\n\tDISPLAY B\r\n' })).toEqual([]);
  });
});
