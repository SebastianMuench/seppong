const { execFileSync } = require('node:child_process');
const { copyFileSync, readFileSync, writeFileSync } = require('node:fs');
const { dirname, join, resolve } = require('node:path');

module.exports = function build() {
  const cwd = resolve(__dirname, '../..');
  const target = 'wasm32-unknown-unknown';
  const dir = join(cwd, 'target/preview');
  const scenes = {
    gameplay: 'charges=13 drop=Forge drop=+PartyBox drop=+ExtraBall ticks=10',
    gallery: 'gallery=Forge ticks=0',
  };
  for (const [name, scene] of Object.entries(scenes)) {
    execFileSync('cargo', ['build', '--locked', '--release', '--features', 'preview',
      '--target', target, '--target-dir', dir], {
      cwd, stdio: 'inherit', env: { ...process.env, SEPPONG_PREVIEW: scene },
    });
    copyFileSync(join(dir, target, 'release/Seppong.wasm'), join(dir, `${name}.wasm`));
  }
  // Use the JS bundle shipped with the locked Rust dependency.
  const metadata = JSON.parse(execFileSync('cargo', ['metadata', '--locked', '--offline',
    '--format-version', '1', '--filter-platform', target], { cwd, maxBuffer: 8 * 1024 * 1024 }));
  const mq = metadata.packages.find(pkg => pkg.name === 'macroquad');
  // Macroquad 0.4.15's strict-mode quad_net plugin assigns an undeclared variable.
  // Match the website bundle's local declaration without modifying Cargo's cache.
  const bundle = readFileSync(join(dirname(mq.manifest_path), 'js/mq_js_bundle.js'), 'utf8');
  // A hoisted declaration preserves the bundle's strict-mode directive.
  writeFileSync(join(dir, 'mq_js_bundle.js'), `${bundle}\nvar register_plugin;\n`);
};
