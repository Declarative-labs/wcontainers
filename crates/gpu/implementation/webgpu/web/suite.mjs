// Runs the shared back-end suite through the WebGPU back end in Chrome, one page a program:
//   node suite.mjs <pkg-dir> <out-file> <list-file>
// <pkg-dir> holds wasm-bindgen's output for the scenes example; <list-file> is the native suite's
// `--list --format terse` output, so a program the page lacks fails instead of going unrun. Writes one
// line per program (`<name>: ok` or `<name>: FAILED <message>`) to <out-file>; exit 1 on any failure.
import { readFile, writeFile } from 'node:fs/promises';
import { serve, launch, adapter } from './chrome.mjs';

const [pkg, out, list] = process.argv.slice(2);
if (!list) throw new Error('usage: node suite.mjs <pkg-dir> <out-file> <list-file>');
const tests = (await readFile(list, 'utf8')).split('\n').map((l) => l.trim().match(/^(\w+): test$/)?.[1]).filter(Boolean);
if (tests.length === 0) throw new Error(`${list} lists no tests`);
const server = await serve(pkg);
const browser = await launch();
const lines = [];
let passed = 0;
try {
  const address = `http://127.0.0.1:${server.address().port}`;
  const first = await browser.newPage();
  await first.goto(`${address}/scenes.html`);
  await adapter(first);
  await first.close();
  for (const test of tests) {
    const page = await browser.newPage();
    page.on('console', (m) => console.log(`${test}: console: ${m.text()}`));
    let verdict;
    try {
      await page.goto(`${address}/suite.html?test=${test}`);
      await page.waitForFunction(() => window.done !== undefined, null, { timeout: 120000 });
      verdict = await page.evaluate(() => window.done);
    } catch (e) {
      verdict = { ok: false, message: `the page did not finish: ${e.message}` };
    }
    await page.close();
    const line = verdict.ok ? `${test}: ok` : `${test}: FAILED ${verdict.message.replace(/\s+/g, ' ')}`;
    if (verdict.ok) passed++;
    console.log(line);
    lines.push(line);
  }
} finally {
  await browser.close();
  server.close();
}
const summary = `suite in chrome: ${passed} passed; ${tests.length - passed} failed`;
console.log(summary);
await writeFile(out, `${lines.join('\n')}\n${summary}\n`);
process.exitCode = passed === tests.length ? 0 : 1;
