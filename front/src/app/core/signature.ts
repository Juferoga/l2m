const TITLE = 'color:#ffffff;background:#0e0e0e;font:600 14px "IBM Plex Sans",sans-serif;padding:6px 10px';
const BODY = 'color:inherit;font:12px "JetBrains Mono",monospace';

export function signConsole(): void {
  console.info(
    '%cLegacy2Modern%c\nCódigo legado, migrado línea por línea.\nDiseño y desarrollo: Juan Felipe Rodríguez Galindo · https://juferoga.pro/?view=visual',
    TITLE,
    BODY,
  );
}
