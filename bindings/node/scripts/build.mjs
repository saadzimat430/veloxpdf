import { execFileSync } from 'node:child_process';
import { copyFileSync } from 'node:fs';
import { join } from 'node:path';
import { fileURLToPath } from 'node:url';

const root = fileURLToPath(new URL('../../../', import.meta.url));
const cargo = (args, stdio) => execFileSync('cargo', args, { cwd: root, encoding: 'utf8', stdio });
const metadata = JSON.parse(cargo(['metadata', '--locked', '--no-deps', '--format-version', '1']));
cargo(['build', '--locked', '--release', '-p', 'veloxpdf-node'], 'inherit');

const library = {
  win32: 'veloxpdf_node.dll',
  darwin: 'libveloxpdf_node.dylib',
  linux: 'libveloxpdf_node.so',
}[process.platform];
copyFileSync(join(metadata.target_directory, 'release', library), new URL('../veloxpdf.node', import.meta.url));
