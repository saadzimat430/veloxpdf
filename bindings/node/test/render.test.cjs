'use strict';

const assert = require('node:assert/strict');
const { execFileSync } = require('node:child_process');
const { writeFileSync } = require('node:fs');
const { createRequire } = require('node:module');
const { resolve } = require('node:path');
const { test } = require('node:test');

const install = process.env.VELOXPDF_TEST_INSTALL;
const { renderHtml, renderHtmlSync } = install
  ? createRequire(resolve(install, 'package.json'))('veloxpdf')
  : require('..');

const html = '<h1>VeloxPDF Node smoke test</h1><p>Bonjour, Montréal</p>';
const options = {
  pageSize: { widthMm: 100, heightMm: 200 },
  orientation: 'landscape',
  marginMm: { top: 10, right: 12, bottom: 10, left: 12 },
  title: 'Node smoke test',
  footer: 'Page {page} of {pages}',
  stylesheets: ['h1 { font-size: 16pt }'],
  compress: false,
};

function assertPdf(bytes) {
  assert.ok(Buffer.isBuffer(bytes));
  assert.match(bytes.toString('latin1', 0, 8), /^%PDF-1\./);
  assert.match(bytes.toString('latin1'), /%%EOF\s*$/);
}

test('CommonJS renders a PDF synchronously and with concurrent worker tasks', async () => {
  assertPdf(renderHtmlSync(html, { pageSize: 'Letter', marginMm: 20 }));
  const results = await Promise.all([renderHtml(html, options), renderHtml(html)]);
  results.forEach(assertPdf);
  assert.match(results[0].toString('latin1'), /\/MediaBox\s*\[\s*0 0 566\.9\d* 283\.4\d*\s*\]/);
  if (process.env.VELOXPDF_TEST_PDF) writeFileSync(process.env.VELOXPDF_TEST_PDF, results[0]);
});

test('ES module exposes both named functions', () => {
  const specifier = install ? 'veloxpdf' : './index.mjs';
  execFileSync(process.execPath, ['--input-type=module', '-e', `
    import { renderHtml, renderHtmlSync } from '${specifier}';
    import assert from 'node:assert/strict';
    assert.ok(Buffer.isBuffer(await renderHtml('<p>ESM</p>')));
    assert.ok(Buffer.isBuffer(renderHtmlSync('<p>ESM</p>')));
  `], { cwd: install || resolve(__dirname, '..') });
});

test('invalid input throws synchronously or rejects the render promise', async () => {
  assert.throws(() => renderHtmlSync(Buffer.from(html)), /html must be a string/);
  assert.throws(() => renderHtmlSync(html, { marginMm: -1 }), /page dimensions and margins/);
  await assert.rejects(renderHtml(html, null), /options must be an object/);
  await assert.rejects(renderHtml(html, { pageSize: 'unknown' }), /Unknown pageSize/);
  await assert.rejects(renderHtml(html, { orientation: 'vertical' }), /Unknown orientation/);
  await assert.rejects(renderHtml('é'.repeat(2 * 1024 * 1024 + 1)), /input limit/);
});
