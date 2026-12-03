#!/usr/bin/env node
// Create the static Tauri updater manifest from the signed Linux and Windows
// updater artifacts downloaded by the release workflow.
import { readFileSync, writeFileSync } from 'node:fs';
import { basename, resolve, dirname } from 'node:path';
import { fileURLToPath } from 'node:url';

const root = resolve(dirname(fileURLToPath(import.meta.url)), '..');
const [version, linuxBundle, windowsBundle] = process.argv.slice(2);
if (!version || !linuxBundle || !windowsBundle) {
  console.error('usage: node scripts/create_update_manifest.mjs <version> <AppImage> <NSIS-setup.exe>');
  process.exit(1);
}

const config = JSON.parse(readFileSync(resolve(root, 'desktop/src-tauri/tauri.conf.json'), 'utf8'));
if (config.version !== version) {
  throw new Error(`release version ${version} does not match tauri.conf.json (${config.version})`);
}

const repo = process.env.GITHUB_REPOSITORY ?? 'ReaperOfVeriod/Polaria';
const tag = `v${version}`;
const baseUrl = `https://github.com/${repo}/releases/download/${tag}`;
const platform = (filename) => ({
  url: `${baseUrl}/${encodeURIComponent(basename(filename))}`,
  signature: readFileSync(`${filename}.sig`, 'utf8').trim(),
});

const manifest = {
  version,
  notes: `Polaria ${tag}. See the release notes on GitHub.`,
  pub_date: new Date().toISOString(),
  platforms: {
    'linux-x86_64': platform(linuxBundle),
    'windows-x86_64': platform(windowsBundle),
  },
};

const output = resolve(root, 'release-assets/latest.json');
writeFileSync(output, `${JSON.stringify(manifest, null, 2)}\n`);
console.log(`Created ${output}`);
