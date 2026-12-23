#!/usr/bin/env node
// Regenerate the three README images from the vn-core interface mockup.
//
//   node scripts/readme-images.mjs [--theme dark|light]
//
// The mockup (mockups/humaipsy/index.html) is the single source for the three
// hero pictures; this script opens each page in a local headless Chrome/Edge at
// the same viewport and writes assets/img1.png, assets/img2.png and
// assets/img3.png. No npm packages, network access or Rust build are needed.
//
// Needs Node 18+ and a Chromium-family browser. Set CHROME_PATH to use a
// browser that is not in a standard location.

import { spawnSync } from 'node:child_process';
import { existsSync, mkdirSync, readFileSync, rmSync, statSync } from 'node:fs';
import path from 'node:path';
import { fileURLToPath, pathToFileURL } from 'node:url';

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..');
const mockup = path.join(root, 'mockups', 'humaipsy', 'index.html');
const viewport = { width: 1600, height: 1000 };
const pages = [
  { page: 'overview', output: path.join(root, 'assets', 'img1.png') },
  { page: 'design', output: path.join(root, 'assets', 'img2.png') },
  { page: 'settings', output: path.join(root, 'assets', 'img3.png') },
];

function usage() {
  console.log('Usage: node scripts/readme-images.mjs [--theme dark|light]');
  console.log('');
  console.log('  --theme dark|light   Palette for the three captures (default: light).');
  console.log('  --help               Show this message.');
  console.log('');
  console.log('Override the browser with CHROME_PATH=/path/to/chrome.');
}

function parseTheme(argv) {
  let theme = 'light';
  for (let index = 0; index < argv.length; index += 1) {
    const argument = argv[index];
    if (argument === '--help' || argument === '-h') {
      usage();
      process.exit(0);
    }
    if (argument === '--theme') {
      theme = argv[++index];
    } else if (argument.startsWith('--theme=')) {
      theme = argument.slice('--theme='.length);
    } else {
      console.error(`Unknown argument: ${argument}`);
      usage();
      process.exit(2);
    }
    if (theme !== 'dark' && theme !== 'light') {
      console.error(`--theme must be dark or light, not ${JSON.stringify(theme)}`);
      process.exit(2);
    }
  }
  return theme;
}

function browserCandidates() {
  const candidates = [];
  if (process.env.CHROME_PATH) {
    candidates.push(process.env.CHROME_PATH);
  }
  if (process.platform === 'win32') {
    for (const base of [
      process.env.ProgramFiles,
      process.env['ProgramFiles(x86)'],
      process.env.LOCALAPPDATA,
    ].filter(Boolean)) {
      candidates.push(
        path.join(base, 'Google', 'Chrome', 'Application', 'chrome.exe'),
        path.join(base, 'Google', 'Chrome Beta', 'Application', 'chrome.exe'),
        path.join(base, 'Microsoft', 'Edge', 'Application', 'msedge.exe'),
        path.join(base, 'Chromium', 'Application', 'chrome.exe'),
      );
    }
  } else if (process.platform === 'darwin') {
    candidates.push(
      '/Applications/Google Chrome.app/Contents/MacOS/Google Chrome',
      '/Applications/Google Chrome Canary.app/Contents/MacOS/Google Chrome Canary',
      '/Applications/Microsoft Edge.app/Contents/MacOS/Microsoft Edge',
      '/Applications/Chromium.app/Contents/MacOS/Chromium',
    );
  } else {
    candidates.push(
      '/usr/bin/google-chrome',
      '/usr/bin/google-chrome-stable',
      '/usr/bin/chromium',
      '/usr/bin/chromium-browser',
      '/snap/bin/chromium',
      '/usr/bin/microsoft-edge',
    );
  }
  return [...new Set(candidates)];
}

function findBrowser() {
  for (const candidate of browserCandidates()) {
    if (existsSync(candidate)) {
      return candidate;
    }
  }
  console.error('No Chromium-family browser was found.');
  console.error('Install Chrome or Edge, or set CHROME_PATH to the browser executable.');
  process.exit(1);
}

function pngDimensions(file) {
  const buffer = readFileSync(file);
  const signature = '89504e470d0a1a0a';
  if (buffer.length < 24 || buffer.subarray(0, 8).toString('hex') !== signature) {
    throw new Error(`${file} is not a PNG`);
  }
  return { width: buffer.readUInt32BE(16), height: buffer.readUInt32BE(20) };
}

function formatBytes(bytes) {
  if (bytes < 1024) return `${bytes} B`;
  if (bytes < 1024 * 1024) return `${(bytes / 1024).toFixed(1)} KB`;
  return `${(bytes / (1024 * 1024)).toFixed(1)} MB`;
}

const theme = parseTheme(process.argv.slice(2));
if (!existsSync(mockup)) {
  console.error(`Missing mockup: ${mockup}`);
  process.exit(1);
}

const browser = findBrowser();
mkdirSync(path.dirname(pages[0].output), { recursive: true });
console.log(`Browser: ${browser}`);
console.log(`Theme:   ${theme}`);
console.log(`Viewport: ${viewport.width}×${viewport.height}`);

for (const { page, output } of pages) {
  rmSync(output, { force: true });
  const url = `${pathToFileURL(mockup).href}?page=${page}&theme=${theme}&capture=1`;
  const args = [
    '--headless=new',
    '--disable-gpu',
    '--force-device-scale-factor=1',
    '--no-first-run',
    '--no-default-browser-check',
    '--disable-extensions',
    `--window-size=${viewport.width},${viewport.height}`,
    '--virtual-time-budget=4000',
    `--screenshot=${output}`,
    url,
  ];
  const result = spawnSync(browser, args, { encoding: 'utf8', windowsHide: true });
  if (result.error) {
    console.error(`Could not run ${browser}: ${result.error.message}`);
    process.exit(1);
  }
  if (result.status !== 0) {
    console.error(`Headless capture of ${page} exited with ${result.status}`);
    if (result.stderr) console.error(result.stderr.trim());
    process.exit(1);
  }
  if (!existsSync(output)) {
    console.error(`Chrome did not write ${path.relative(root, output)}`);
    if (result.stderr) console.error(result.stderr.trim());
    process.exit(1);
  }
  const dimensions = pngDimensions(output);
  if (dimensions.width !== viewport.width || dimensions.height !== viewport.height) {
    console.error(
      `${path.relative(root, output)} is ${dimensions.width}×${dimensions.height}; ` +
        `expected ${viewport.width}×${viewport.height}. Is the page taller than the viewport?`,
    );
    process.exit(1);
  }
  console.log(
    `wrote ${path.relative(root, output).replaceAll('\\', '/')} ` +
      `(${dimensions.width}×${dimensions.height}, ${formatBytes(statSync(output).size)})`,
  );
}

console.log('Done. The README already points at assets/img1.png, img2.png and img3.png.');
