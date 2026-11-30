import { execFileSync } from 'node:child_process';
import { cpSync, mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';

const source = fileURLToPath(new URL('../', import.meta.url));
const root = fileURLToPath(new URL('../../../', import.meta.url));
const loadJson = (name) => JSON.parse(readFileSync(join(source, name), 'utf8'));
const manifest = loadJson('package.json');
const platforms = loadJson('platforms.json');
const [output, binary, notices] = process.argv.slice(2);
const platformKey = `${process.platform}-${process.arch}`;
const suffix = platforms[platformKey];
if (!output || !binary || !notices || !suffix) {
  throw new Error('Usage on a supported platform: node pack.mjs <output-directory> <addon> <native-notice-directory>');
}
if (process.env.GITHUB_REF_TYPE === 'tag' && process.env.GITHUB_REF_NAME !== `v${manifest.version}`) {
  throw new Error(`The release tag must match the npm package version v${manifest.version}.`);
}

const destination = resolve(output);
mkdirSync(destination, { recursive: true });
const stage = mkdtempSync(join(destination, '.stage-'));
const platformName = `${manifest.name}-${suffix}`;
const pack = (directory, pkg) => {
  writeFileSync(join(directory, 'package.json'), `${JSON.stringify(pkg, null, 2)}\n`);
  cpSync(join(root, 'LICENSE'), join(directory, 'LICENSE'));
  execFileSync(process.execPath, [process.env.npm_execpath, 'pack', '--quiet', '--pack-destination', destination], {
    cwd: directory,
    stdio: 'inherit',
  });
};

try {
  const native = join(stage, 'native');
  const wrapper = join(stage, 'wrapper');
  mkdirSync(native);
  mkdirSync(wrapper);
  cpSync(binary, join(native, 'veloxpdf.node'));
  cpSync(join(notices, 'third-party'), join(native, 'third-party'), { recursive: true });
  cpSync(join(notices, 'OFL-NotoSans.txt'), join(native, 'OFL-NotoSans.txt'));
  const { name, version, license, repository, engines, publishConfig, files } = manifest;
  pack(native, {
    name: platformName,
    version,
    description: `VeloxPDF native addon for ${suffix}`,
    license,
    repository,
    engines,
    publishConfig,
    os: [process.platform],
    cpu: [process.arch],
    ...(process.platform === 'linux' ? { libc: ['glibc'] } : {}),
    main: 'veloxpdf.node',
    files: ['veloxpdf.node', 'third-party', 'OFL-NotoSans.txt'],
  });
  for (const file of [...files, 'README.md']) {
    cpSync(join(source, file), join(wrapper, file));
  }
  pack(wrapper, {
    ...manifest,
    private: undefined,
    scripts: undefined,
    optionalDependencies: Object.fromEntries(
      Object.values(platforms).map((suffix) => [`${name}-${suffix}`, version]),
    ),
  });
} finally {
  rmSync(stage, { recursive: true, force: true });
}
