/** The terminal and offline page send the same two documents to fc_weighed. */
export const fileLimit = 256 * 1024;
export class BadInput extends Error {}

export function decodeDocument(bytes: Uint8Array) {
  if (bytes.length > fileLimit) throw new BadInput("Input exceeds 256 KiB.");
  // Keep any byte-order mark. Never replace an ill-formed sequence in a record.
  const text = new TextDecoder("utf-8", { fatal: true, ignoreBOM: true }).decode(bytes);
  if (!text.trim() || /[\x00\x1f]/.test(text)) throw new BadInput("Expected nonempty text without NUL or a field separator.");
  return text;
}

export function validateDocument(doc: string) {
  // The editor can supply new text without loading a file. Encoding must not change any character.
  if (doc.length > fileLimit) throw new BadInput("Input exceeds 256 KiB.");
  if (decodeDocument(new TextEncoder().encode(doc)) !== doc) throw new BadInput("Invalid Unicode in the document.");
  // The installed module splits at the first marker, even inside a multiline TOML value.
  if (/^%%(?:RECORD|ARGS)%%$/m.test(doc)) throw new BadInput("A weighing document contains a reserved delimiter line.");
}

export function weighingText(recipe: string, record: string) {
  validateDocument(recipe);
  validateDocument(record);
  return `${recipe}\n%%RECORD%%\n${record}\n%%ARGS%%\n`;
}
