import type { Buffer } from 'node:buffer';

export type PageSize = 'A3' | 'A4' | 'A5' | 'Letter' | 'Legal' | {
  widthMm: number;
  heightMm: number;
};

export interface PageMargins {
  top: number;
  right: number;
  bottom: number;
  left: number;
}

export interface RenderOptions {
  pageSize?: PageSize;
  orientation?: 'portrait' | 'landscape';
  marginMm?: number | PageMargins;
  title?: string;
  author?: string;
  /** Plain text with optional {page} and {pages} placeholders. */
  header?: string;
  /** Plain text with optional {page} and {pages} placeholders. */
  footer?: string;
  headerSpacingMm?: number;
  footerSpacingMm?: number;
  stylesheets?: string[];
  repeatTableFooters?: boolean;
  compress?: boolean;
}

/** Render on a worker thread and return the PDF bytes. */
export function renderHtml(html: string, options?: RenderOptions): Promise<Buffer>;
/** Render on the calling thread and return the PDF bytes. */
export function renderHtmlSync(html: string, options?: RenderOptions): Buffer;
