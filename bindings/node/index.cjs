'use strict';

const { Buffer } = require('node:buffer');
const { existsSync } = require('node:fs');
const { join } = require('node:path');
const platforms = require('./platforms.json');

function loadBinding() {
  const key = `${process.platform}-${process.arch}`;
  const suffix = platforms[key];
  if (!suffix || (process.platform === 'linux' && !process.report.getReport().header.glibcVersionRuntime)) {
    throw new Error(`VeloxPDF does not provide a native binary for ${key} (Linux requires glibc).`);
  }

  const local = join(__dirname, 'veloxpdf.node');
  if (existsSync(local)) return require(local);

  const packageName = `veloxpdf-${suffix}`;
  let binary;
  try {
    binary = require.resolve(packageName);
  } catch (error) {
    if (error.code !== 'MODULE_NOT_FOUND') throw error;
    throw new Error(
      `Missing ${packageName}. Install veloxpdf with optional dependencies enabled.`,
      { cause: error },
    );
  }
  return require(binary);
}

const binding = loadBinding();
const maxInputBytes = binding.maxInputBytes();

function validateInput(html, options) {
  if (typeof html !== 'string') throw new TypeError('html must be a string');
  if (html.length > maxInputBytes || Buffer.byteLength(html, 'utf8') > maxInputBytes) {
    throw new RangeError(`HTML exceeds the ${maxInputBytes}-byte input limit`);
  }
  if (options !== undefined && (options === null || typeof options !== 'object' || Array.isArray(options))) {
    throw new TypeError('options must be an object');
  }
}

async function renderHtml(html, options) {
  validateInput(html, options);
  return binding.renderHtml(html, options);
}

function renderHtmlSync(html, options) {
  validateInput(html, options);
  return binding.renderHtmlSync(html, options);
}

module.exports = { renderHtml, renderHtmlSync };
