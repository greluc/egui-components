import { execFileSync } from 'node:child_process';
import { readFileSync, writeFileSync } from 'node:fs';
import { createRequire } from 'node:module';
import { homedir } from 'node:os';
import { dirname, join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';

const { buildSync } = createRequire(new URL('./tests/package.json', import.meta.url))('esbuild-wasm');
const web = dirname(fileURLToPath(import.meta.url));
const root = dirname(web);
const target = 'wasm32-unknown-unknown';
const check = process.argv.includes('--check');
const cli = 'wasm-bindgen';
const options = { cwd: root, encoding: 'utf8' };
const version = execFileSync(cli, ['--version'], options).trim();
if (version !== 'wasm-bindgen 0.2.131') throw new Error('Expected wasm-bindgen 0.2.131, got ' + version);

const metadata = JSON.parse(execFileSync('cargo', [
    'metadata', '--format-version', '1', '--locked', '--no-deps'
], options));
const cargoHome = resolve(process.env.CARGO_HOME ?? join(homedir(), '.cargo'));
const flags = ['--remap-path-prefix=' + root + '=/flieder', '--remap-path-prefix=' + cargoHome + '=/cargo'];
execFileSync('cargo', [
    'build', '--locked', '-p', 'flieder-web', '--profile', 'web', '--target', target, '--example', 'flieder_input'
], { cwd: root, stdio: 'inherit', env: { ...process.env, CARGO_ENCODED_RUSTFLAGS: flags.join('\x1f') } });

const build = join(metadata.target_directory, target, 'web');
const out = join(build, 'bindings');
execFileSync(cli, [
    '--target', 'web', '--no-typescript', '--omit-default-module-path',
    '--remove-name-section', '--remove-producers-section', '--out-dir', out,
    join(build, 'examples', 'flieder_input.wasm')
], { cwd: root, stdio: 'inherit' });

const wasm = readFileSync(join(out, 'flieder_input_bg.wasm'));
if (!WebAssembly.validate(wasm) || wasm.includes(cargoHome) || wasm.includes(root)) {
    throw new Error('Invalid or machine-specific WebAssembly module');
}
const bundle = buildSync({
    absWorkingDir: out,
    stdin: {
        contents: readFileSync(join(web, 'input-loader.js'), 'utf8'),
        sourcefile: 'input-loader.js',
        resolveDir: out
    },
    loader: { '.wasm': 'binary' },
    bundle: true,
    format: 'iife',
    platform: 'browser',
    write: false
});
const output = bundle.outputFiles[0].text;
if (output.includes('fetch(') || output.includes('document.currentScript') || output.includes('</script')) {
    throw new Error('The offline bundle must be safe to inline without a module URL');
}
const path = join(web, 'input.js');
if (check) {
    if (readFileSync(path, 'utf8') !== output) throw new Error('Rebuild web/input.js with node web/build-input.mjs');
} else {
    writeFileSync(path, output);
}
