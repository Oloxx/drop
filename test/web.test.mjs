// El cliente web, de extremo a extremo: dos pestanas de Chrome contra la app
// de verdad, un archivo, SHA-256 al final. Es la version corta de `npm run
// bench`, metida en la suite para que un cambio en app.js lo pille el CI y no
// el primero que lo pruebe a mano.
//
// Necesita Chrome instalado (playwright-core no lo descarga). Sin Chrome el
// caso se salta, salvo con DROP_REQUIRE_CHROME=1, que es lo que pone el CI para
// que un runner sin navegador falle en vez de pasar en silencio.
//
// Lo que NO mide: velocidad. Las dos pestanas comparten una CPU y eso es lo que
// dice el numero; para eso esta `npm run bench` (ver CONTRIBUTING.md).
import test from 'node:test';
import assert from 'node:assert/strict';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import crypto from 'node:crypto';
import { spawn } from 'node:child_process';

import { startServer, findChrome, CHROME_ARGS, ROOT, open as openSocket, sleep } from './helpers.mjs';
import { crc32Update } from '../public/shared/zip.js';

const CHROME = findChrome();
const REQUIRED = process.env.DROP_REQUIRE_CHROME === '1';
const sha256 = (buf) => crypto.createHash('sha256').update(buf).digest('hex');

// 6 MB: mas de una ventana de acuses (ACK_EVERY, 2 MB) y de un `HIGH_WATER`
// bajo, para que el control de flujo y los acuses tengan que actuar de verdad.
const SIZE = 6 * 1024 * 1024;

test('web -> web: un archivo llega entero y verificado entre dos pestanas', { skip: !CHROME && !REQUIRED && 'sin Chrome (CHROME_PATH)', timeout: 120_000 }, async (t) => {
  assert.ok(CHROME, 'DROP_REQUIRE_CHROME=1 pero no hay Chrome: indicalo con CHROME_PATH');
  const { chromium } = await import('playwright-core');
  const srv = await startServer();
  t.after(() => srv.stop());
  const browser = await chromium.launch({ executablePath: CHROME, headless: true, args: CHROME_ARGS });
  t.after(() => browser.close());
  const context = await browser.newContext({ acceptDownloads: true });

  const body = crypto.randomBytes(SIZE);
  const errors = [];
  const watch = (page, tag) => page.on('console', (m) => {
    if (m.type() === 'error' && !/404/.test(m.text())) errors.push(`[${tag}] ${m.text()}`);
  });

  // ---------------------------------------------------------------- emisor
  const sender = await context.newPage();
  watch(sender, 'emisor');
  await sender.goto(srv.http, { waitUntil: 'domcontentloaded' });
  await sender.evaluate((b64) => {
    const bin = atob(b64);
    const bytes = new Uint8Array(bin.length);
    for (let i = 0; i < bin.length; i++) bytes[i] = bin.charCodeAt(i);
    const file = new File([bytes], 'carga.bin', { type: 'application/octet-stream' });
    const dt = new DataTransfer();
    dt.items.add(file);
    const input = document.getElementById('file-input');
    input.files = dt.files;
    input.dispatchEvent(new Event('change', { bubbles: true }));
  }, body.toString('base64'));
  await sender.click('#create-link');
  await sender.waitForFunction(() => document.getElementById('link-out').value.includes('#'), null, { timeout: 15_000 });
  const link = await sender.inputValue('#link-out');
  assert.match(link, /#\d{4}(-[a-z]+){4}$/, 'el enlace lleva el codigo en el fragmento');

  // -------------------------------------------------------------- receptor
  const receiver = await context.newPage();
  watch(receiver, 'receptor');
  const downloaded = new Promise((resolve) => receiver.on('download', resolve));
  await receiver.goto(link, { waitUntil: 'domcontentloaded' });
  await receiver.waitForSelector('#accept:visible', { timeout: 20_000 });
  assert.match(await receiver.textContent('#offer-title'), /1 file · 6\.0 MB/);

  // Las dos pestanas ensenan la misma huella: es lo que se compara de viva voz.
  await sender.waitForSelector('.peer .peer-sas:visible', { timeout: 20_000 });
  const words = (s) => (s.match(/[a-z]+-[a-z]+-[a-z]+/) || [])[0];
  const senderSas = words(await sender.textContent('.peer .peer-sas'));
  const receiverSas = words(await receiver.textContent('#offer-sas'));
  assert.ok(senderSas && receiverSas, 'las dos pestanas deberian ensenar la huella');
  assert.equal(senderSas, receiverSas, 'la huella no cuadra entre emisor y receptor');

  await receiver.click('#accept');

  // El emisor marca "delivered" cuando el receptor confirma el ultimo byte, y
  // el receptor "received" con el hash ya comprobado.
  await sender.waitForFunction(
    () => /delivered/.test(document.querySelector('.peer .state')?.textContent || ''),
    null, { timeout: 60_000 });
  await receiver.waitForFunction(
    () => /received/.test(document.querySelector('.peer .state')?.textContent || ''),
    null, { timeout: 60_000 });
  assert.match(await receiver.textContent('.peer .state'), /verified/);
  // Accesible: la barra dice su valor y el final se anuncia aunque nadie mire.
  assert.equal(await receiver.getAttribute('.peer .bar', 'role'), 'progressbar');
  assert.equal(await receiver.getAttribute('.peer .bar', 'aria-valuenow'), '100');
  await receiver.waitForFunction(() => /inbound: received/.test(document.getElementById('announce').textContent), null, { timeout: 5_000 });

  const dl = await downloaded;
  assert.equal(dl.suggestedFilename(), 'carga.bin');
  const got = fs.readFileSync(await dl.path());
  assert.equal(got.length, body.length);
  assert.equal(sha256(got), sha256(body), 'lo descargado no es lo que se envio');
  assert.deepEqual(errors, [], 'la consola no deberia tener errores');
});

// Montaje comun de los casos de corte: emisor con un archivo pequeno y receptor
// con la oferta a la vista (DataChannel abierto, sin aceptar todavia).
async function offerReady(t, srv, context, size = 512 * 1024) {
  const body = crypto.randomBytes(size);
  const sender = await context.newPage();
  await sender.goto(srv.http, { waitUntil: 'domcontentloaded' });
  await sender.evaluate((b64) => {
    const bin = atob(b64);
    const bytes = Uint8Array.from(bin, (ch) => ch.charCodeAt(0));
    const dt = new DataTransfer();
    dt.items.add(new File([bytes], 'corte.bin'));
    const input = document.getElementById('file-input');
    input.files = dt.files;
    input.dispatchEvent(new Event('change', { bubbles: true }));
  }, body.toString('base64'));
  await sender.click('#create-link');
  await sender.waitForFunction(() => document.getElementById('link-out').value.includes('#'), null, { timeout: 15_000 });
  const link = await sender.inputValue('#link-out');
  const receiver = await context.newPage();
  await receiver.goto(link, { waitUntil: 'domcontentloaded' });
  await receiver.waitForSelector('#accept:visible', { timeout: 20_000 });
  return { sender, receiver, body };
}

test('web: los cortes conocidos acaban con un mensaje, no en un handshake eterno', { skip: !CHROME && !REQUIRED && 'sin Chrome (CHROME_PATH)', timeout: 120_000 }, async (t) => {
  assert.ok(CHROME, 'DROP_REQUIRE_CHROME=1 pero no hay Chrome: indicalo con CHROME_PATH');
  const { chromium } = await import('playwright-core');
  const browser = await chromium.launch({ executablePath: CHROME, headless: true, args: CHROME_ARGS });
  t.after(() => browser.close());

  // 1. El emisor cierra la pestana antes de que el receptor acepte: la oferta
  //    se retira y se explica, con el cuadro para teclear otro codigo.
  {
    const srv = await startServer();
    // Aunque el caso falle: un servidor hijo vivo deja `node --test` esperando.
    t.after(() => srv.stop());
    const context = await browser.newContext({ acceptDownloads: true });
    const { sender, receiver } = await offerReady(t, srv, context);
    await sender.close();
    await receiver.waitForSelector('#join-error:visible', { timeout: 20_000 });
    assert.match(await receiver.textContent('#join-error'), /sender closed the channel/);
    assert.equal(await receiver.isVisible('#accept'), false, 'la oferta no deberia seguir a la vista');
    assert.equal(await receiver.isVisible('#retry-box'), true);
    await context.close();
    srv.stop();
  }

  // 2. El servidor cae con el DataChannel ya abierto: la transferencia no lo
  //    necesita y tiene que terminar igual. Es la promesa de "el servidor solo
  //    empareja", puesta a prueba.
  {
    const srv = await startServer();
    t.after(() => srv.stop());
    const context = await browser.newContext({ acceptDownloads: true });
    const { sender, receiver, body } = await offerReady(t, srv, context);
    const downloaded = new Promise((resolve) => receiver.on('download', resolve));
    srv.proc.kill('SIGKILL');
    await receiver.waitForFunction(() => /uplink lost/.test(document.getElementById('status').textContent), null, { timeout: 10_000 });
    assert.equal(await receiver.isVisible('#accept'), true, 'con el canal abierto la oferta sigue valiendo');
    await receiver.click('#accept');
    await sender.waitForFunction(
      () => /delivered/.test(document.querySelector('.peer .state')?.textContent || ''),
      null, { timeout: 60_000 });
    const got = fs.readFileSync(await (await downloaded).path());
    assert.equal(sha256(got), sha256(body));
    await context.close();
  }
});

// Seleccion en la oferta (#10): de tres archivos se desmarca uno, llegan los
// otros dos y el emisor da por entregado lo pedido, no el lote.
test('web -> web: el receptor elige que archivos baja', { skip: !CHROME && !REQUIRED && 'sin Chrome (CHROME_PATH)', timeout: 120_000 }, async (t) => {
  assert.ok(CHROME, 'DROP_REQUIRE_CHROME=1 pero no hay Chrome: indicalo con CHROME_PATH');
  const { chromium } = await import('playwright-core');
  const srv = await startServer();
  t.after(() => srv.stop());
  const browser = await chromium.launch({ executablePath: CHROME, headless: true, args: CHROME_ARGS });
  t.after(() => browser.close());
  const context = await browser.newContext({ acceptDownloads: true });

  const bodies = {
    'uno.bin': crypto.randomBytes(300 * 1024),
    'dos.bin': crypto.randomBytes(200 * 1024),
    'tres.bin': crypto.randomBytes(100 * 1024),
  };
  const sender = await context.newPage();
  await sender.goto(srv.http, { waitUntil: 'domcontentloaded' });
  await sender.evaluate((list) => {
    const dt = new DataTransfer();
    for (const [name, b64] of list) {
      const bin = atob(b64);
      dt.items.add(new File([Uint8Array.from(bin, (ch) => ch.charCodeAt(0))], name));
    }
    const input = document.getElementById('file-input');
    input.files = dt.files;
    input.dispatchEvent(new Event('change', { bubbles: true }));
  }, Object.entries(bodies).map(([name, body]) => [name, body.toString('base64')]));
  await sender.click('#create-link');
  await sender.waitForFunction(() => document.getElementById('link-out').value.includes('#'), null, { timeout: 15_000 });
  const link = await sender.inputValue('#link-out');

  const receiver = await context.newPage();
  const downloads = [];
  receiver.on('download', (d) => downloads.push(d));
  await receiver.goto(link, { waitUntil: 'domcontentloaded' });
  await receiver.waitForSelector('#accept:visible', { timeout: 20_000 });
  assert.match(await receiver.textContent('#offer-title'), /^3 files/);

  // `select none` y marcar dos, pulsando en el nombre (es el <label>).
  await receiver.click('#pick-all');
  assert.equal(await receiver.isDisabled('#accept'), true, 'sin nada marcado no se puede aceptar');
  await receiver.click('#offer-list label:text("uno.bin")');
  await receiver.click('#offer-list label:text("tres.bin")');
  assert.match(await receiver.textContent('#offer-title'), /^2 of 3 files · 400 KB/);
  assert.equal((await receiver.textContent('#accept')).trim(), 'receive 2');

  await receiver.click('#accept');
  await sender.waitForFunction(
    () => /delivered/.test(document.querySelector('.peer .state')?.textContent || ''),
    null, { timeout: 60_000 });
  await receiver.waitForFunction(
    () => /received/.test(document.querySelector('.peer .state')?.textContent || ''),
    null, { timeout: 60_000 });
  // El no elegido queda tachado en la lista.
  assert.equal(await receiver.getAttribute('#offer-list li:nth-child(2)', 'class'), 'skipped');

  const deadline = Date.now() + 10_000;
  while (downloads.length < 2 && Date.now() < deadline) await new Promise((r) => setTimeout(r, 100));
  const got = Object.fromEntries(await Promise.all(downloads.map(async (d) => [d.suggestedFilename(), fs.readFileSync(await d.path())])));
  assert.deepEqual(Object.keys(got).sort(), ['tres.bin', 'uno.bin']);
  assert.equal(sha256(got['uno.bin']), sha256(bodies['uno.bin']));
  assert.equal(sha256(got['tres.bin']), sha256(bodies['tres.bin']));
});

// Reanudar Web -> CLI (#58): un `drop recv` que se corta a medias deja su
// `.part`; al relanzarlo, el emisor web comprueba el prefijo y sigue desde ahi.
// Y un `.part` que no es de este archivo no se cose: va entero a otro nombre.
test('web -> CLI: un drop recv cortado sigue desde su .part', { skip: !CHROME && !REQUIRED && 'sin Chrome (CHROME_PATH)', timeout: 180_000 }, async (t) => {
  assert.ok(CHROME, 'DROP_REQUIRE_CHROME=1 pero no hay Chrome: indicalo con CHROME_PATH');
  const { chromium } = await import('playwright-core');
  const { spawn } = await import('node:child_process');
  const path = await import('node:path');
  const os = await import('node:os');
  const { cliSpawnTarget } = await import('./helpers.mjs');
  const strip = (s) => s.replace(/\x1b\[[0-9;]*m/g, '');
  const runCli = (args) => {
    const [cmd, cmdArgs] = cliSpawnTarget(args);
    const p = spawn(cmd, cmdArgs, { env: { ...process.env, DROP_NO_UPNP: '1' } });
    p.out = '';
    p.stdout.on('data', (d) => { p.out += strip(String(d)); });
    p.stderr.on('data', (d) => { p.out += strip(String(d)); });
    p.exited = new Promise((resolve) => p.on('close', resolve));
    t.after(() => p.kill('SIGKILL'));
    return p;
  };

  const srv = await startServer();
  t.after(() => srv.stop());
  const browser = await chromium.launch({ executablePath: CHROME, headless: true, args: CHROME_ARGS });
  t.after(() => browser.close());
  const context = await browser.newContext();
  const work = fs.mkdtempSync(path.join(os.tmpdir(), 'drop-web-resume-'));
  t.after(() => fs.rmSync(work, { recursive: true, force: true }));

  const body = crypto.randomBytes(24 * 1024 * 1024);
  const sender = await context.newPage();
  await sender.goto(srv.http, { waitUntil: 'domcontentloaded' });
  await sender.evaluate((b64) => {
    const bin = atob(b64);
    const dt = new DataTransfer();
    dt.items.add(new File([Uint8Array.from(bin, (ch) => ch.charCodeAt(0))], 'grande.bin'));
    const input = document.getElementById('file-input');
    input.files = dt.files;
    input.dispatchEvent(new Event('change', { bubbles: true }));
  }, body.toString('base64'));
  await sender.click('#create-link');
  await sender.waitForFunction(() => document.getElementById('code-out').value.length > 10, null, { timeout: 15_000 });
  const code = await sender.inputValue('#code-out');

  // 1. Primer intento, frenado para poder cortarlo a medias.
  const out = path.join(work, 'destino');
  const part = path.join(out, 'grande.bin.part');
  const first = runCli(['recv', code, '--server', srv.http, '-o', out, '--limit', '4M']);
  const deadline = Date.now() + 60_000;
  while (!(fs.existsSync(part) && fs.statSync(part).size >= 6 * 1024 * 1024)) {
    assert.ok(Date.now() < deadline, `el primer intento no llega a 6 MB:\n${first.out}`);
    await new Promise((r) => setTimeout(r, 100));
  }
  first.kill('SIGKILL');
  await first.exited;
  const kept = fs.statSync(part).size;
  assert.ok(kept > 0 && kept < body.length);

  // 2. El mismo comando: pide el prefijo, el emisor web lo acepta y sigue.
  const second = runCli(['recv', code, '--server', srv.http, '-o', out]);
  assert.equal(await second.exited, 0, `el segundo intento falló:\n${second.out}`);
  assert.match(second.out, /Resuming grande\.bin from/);
  assert.equal(sha256(fs.readFileSync(path.join(out, 'grande.bin'))), sha256(body));
  assert.equal(fs.existsSync(part), false, 'el .part pasa a ser el archivo');
  await sender.waitForFunction(
    () => [...document.querySelectorAll('.peer .state')].some((el) => /delivered/.test(el.textContent)),
    null, { timeout: 15_000 });

  // 3. Un .part de otra cosa con el mismo nombre: el emisor lo rechaza, llega
  //    entero a `grande (2).bin` y el .part se queda como estaba.
  const other = path.join(work, 'otro');
  fs.mkdirSync(other);
  fs.writeFileSync(path.join(other, 'grande.bin.part'), crypto.randomBytes(1024 * 1024));
  const third = runCli(['recv', code, '--server', srv.http, '-o', other]);
  assert.equal(await third.exited, 0, `el tercer intento falló:\n${third.out}`);
  assert.equal(sha256(fs.readFileSync(path.join(other, 'grande (2).bin'))), sha256(body));
  assert.equal(fs.statSync(path.join(other, 'grande.bin.part')).size, 1024 * 1024);
});

function readZip(buf) {
  let eocdOff = -1;
  for (let i = buf.length - 22; i >= Math.max(0, buf.length - 65557); i--) {
    if (buf.readUInt32LE(i) === 0x06054b50) { eocdOff = i; break; }
  }
  assert.ok(eocdOff >= 0, 'el archivo descargado no tiene cabecera EOCD de ZIP');
  const count = buf.readUInt16LE(eocdOff + 10);
  let p = buf.readUInt32LE(eocdOff + 16);
  const out = {};
  for (let i = 0; i < count; i++) {
    assert.equal(buf.readUInt32LE(p), 0x02014b50);
    const crc = buf.readUInt32LE(p + 16);
    const size = buf.readUInt32LE(p + 24);
    const nameLen = buf.readUInt16LE(p + 28);
    const extraLen = buf.readUInt16LE(p + 30);
    const commentLen = buf.readUInt16LE(p + 32);
    const lfhOff = buf.readUInt32LE(p + 42);
    const name = buf.subarray(p + 46, p + 46 + nameLen).toString('utf8');
    p += 46 + nameLen + extraLen + commentLen;

    const lfhNameLen = buf.readUInt16LE(lfhOff + 26);
    const lfhExtraLen = buf.readUInt16LE(lfhOff + 28);
    const start = lfhOff + 30 + lfhNameLen + lfhExtraLen;
    const data = buf.subarray(start, start + size);
    assert.equal(crc32Update(0, data), crc, `CRC-32 corrupto en ${name}`);
    out[name] = data;
  }
  return out;
}

// Empaquetado en .zip al vuelo en el receptor web:
//   1. Un lote grande (>= 4 archivos y > SW_MIN, 34 MB) marca .zip por defecto
//      y baja en streaming por el Service Worker como `drop-files.zip`.
//   2. Con pocos archivos sueltos la casilla empieza desmarcada y al marcarla
//      se juntan en `drop-files.zip`.
//   3. CLI -> web enviando una carpeta sigue llegando intacta en `<carpeta>.zip`.
test('web: lotes de archivos bajan en streaming como .zip', { skip: !CHROME && !REQUIRED && 'sin Chrome (CHROME_PATH)', timeout: 180_000 }, async (t) => {
  assert.ok(CHROME, 'DROP_REQUIRE_CHROME=1 pero no hay Chrome: indicalo con CHROME_PATH');
  const { chromium } = await import('playwright-core');
  const srv = await startServer();
  t.after(() => srv.stop());
  const browser = await chromium.launch({ executablePath: CHROME, headless: true, args: CHROME_ARGS });
  t.after(() => browser.close());

  const fillDeterministic = (len, seed) => {
    const out = Buffer.allocUnsafe(len);
    let x = seed >>> 0;
    for (let i = 0; i < len; i += 4) {
      x ^= x << 13; x ^= x >>> 17; x ^= x << 5;
      const rem = Math.min(4, len - i);
      for (let j = 0; j < rem; j++) out[i + j] = (x >>> (j * 8)) & 0xff;
    }
    return out;
  };

  // ----------------------------------------- 1. Web -> Web lote 34 MB (SW)
  {
    const context = await browser.newContext({ acceptDownloads: true });
    t.after(() => context.close());
    const errors = [];
    const watch = (p, tag) => p.on('console', (m) => {
      if (m.type() === 'error' && !/404/.test(m.text())) errors.push(`[${tag}] ${m.text()}`);
    });

    const s1 = 18 * 1024 * 1024;
    const s2 = 16 * 1024 * 1024;
    const sender = await context.newPage();
    watch(sender, 'emisor');
    await sender.goto(srv.http, { waitUntil: 'domcontentloaded' });
    assert.equal(await sender.$('#folder-input'), null, 'la web no deberia tener selector de carpetas');
    assert.equal(await sender.$('#pick-folder'), null, 'la web no deberia ofrecer elegir carpetas');
    await sender.evaluate(([len1, len2]) => {
      const make = (len, seed) => {
        const bytes = new Uint8Array(len);
        let x = seed >>> 0;
        for (let i = 0; i < len; i += 4) {
          x ^= x << 13; x ^= x >>> 17; x ^= x << 5;
          const rem = Math.min(4, len - i);
          for (let j = 0; j < rem; j++) bytes[i + j] = (x >>> (j * 8)) & 0xff;
        }
        return bytes;
      };
      const dt = new DataTransfer();
      dt.items.add(new File([make(len1, 101)], 'parte1.bin'));
      dt.items.add(new File([make(len2, 202)], 'parte2.bin'));
      dt.items.add(new File(['hola\n'], 'nota.txt'));
      dt.items.add(new File([new Uint8Array(0)], 'vacio.bin'));
      const input = document.getElementById('file-input');
      input.files = dt.files;
      input.dispatchEvent(new Event('change', { bubbles: true }));
    }, [s1, s2]);
    await sender.click('#create-link');
    await sender.waitForFunction(() => document.getElementById('link-out').value.includes('#'), null, { timeout: 15_000 });
    const link = await sender.inputValue('#link-out');

    const receiver = await context.newPage();
    watch(receiver, 'receptor');
    const downloaded = new Promise((resolve) => receiver.on('download', resolve));
    await receiver.goto(link, { waitUntil: 'domcontentloaded' });
    await receiver.waitForSelector('#as-zip:visible', { timeout: 20_000 });
    assert.equal(await receiver.isChecked('#as-zip'), true, 'un lote de >= 4 archivos deberia marcar .zip por defecto');
    await receiver.waitForFunction(() => /Streamed as a single \.zip/.test(document.getElementById('offer-hint').textContent), null, { timeout: 10_000 });

    await receiver.click('#accept');
    await sender.waitForFunction(() => /delivered/.test(document.querySelector('.peer .state')?.textContent || ''), null, { timeout: 90_000 });
    await receiver.waitForFunction(() => /received/.test(document.querySelector('.peer .state')?.textContent || ''), null, { timeout: 90_000 });

    const dl = await downloaded;
    assert.equal(dl.suggestedFilename(), 'drop-files.zip');
    const entries = readZip(fs.readFileSync(await dl.path()));
    assert.deepEqual(Object.keys(entries).sort(), ['nota.txt', 'parte1.bin', 'parte2.bin', 'vacio.bin']);
    assert.equal(entries['nota.txt'].toString('utf8'), 'hola\n');
    assert.equal(entries['vacio.bin'].length, 0);
    assert.equal(sha256(entries['parte1.bin']), sha256(fillDeterministic(s1, 101)));
    assert.equal(sha256(entries['parte2.bin']), sha256(fillDeterministic(s2, 202)));
    assert.deepEqual(errors, []);
  }

  // ------------------------- 2. Web -> Web archivos sueltos con toggle manual
  {
    const context = await browser.newContext({ acceptDownloads: true });
    t.after(() => context.close());
    const a = crypto.randomBytes(64 * 1024);
    const b = crypto.randomBytes(32 * 1024);
    const sender = await context.newPage();
    await sender.goto(srv.http, { waitUntil: 'domcontentloaded' });
    await sender.evaluate(([b1, b2]) => {
      const toFile = (b64, name) => new File([Uint8Array.from(atob(b64), (c) => c.charCodeAt(0))], name);
      const dt = new DataTransfer();
      dt.items.add(toFile(b1, 'uno.bin'));
      dt.items.add(toFile(b2, 'dos.bin'));
      const input = document.getElementById('file-input');
      input.files = dt.files;
      input.dispatchEvent(new Event('change', { bubbles: true }));
    }, [a.toString('base64'), b.toString('base64')]);
    await sender.click('#create-link');
    await sender.waitForFunction(() => document.getElementById('link-out').value.includes('#'), null, { timeout: 15_000 });
    const link = await sender.inputValue('#link-out');

    const receiver = await context.newPage();
    const downloaded = new Promise((resolve) => receiver.on('download', resolve));
    await receiver.goto(link, { waitUntil: 'domcontentloaded' });
    await receiver.waitForSelector('#as-zip:visible', { timeout: 20_000 });
    assert.equal(await receiver.isChecked('#as-zip'), false, 'dos archivos sueltos no deberian forzar .zip por defecto');
    await receiver.click('#zip-opt');
    assert.equal(await receiver.isChecked('#as-zip'), true);

    await receiver.click('#accept');
    await receiver.waitForFunction(() => /received/.test(document.querySelector('.peer .state')?.textContent || ''), null, { timeout: 60_000 });
    const dl = await downloaded;
    assert.equal(dl.suggestedFilename(), 'drop-files.zip');
    const entries = readZip(fs.readFileSync(await dl.path()));
    assert.deepEqual(Object.keys(entries).sort(), ['dos.bin', 'uno.bin']);
    assert.equal(sha256(entries['uno.bin']), sha256(a));
    assert.equal(sha256(entries['dos.bin']), sha256(b));
  }

  // ------------------------------ 3. CLI send <carpeta> -> Web como .zip
  {
    const context = await browser.newContext({ acceptDownloads: true });
    t.after(() => context.close());
    const work = fs.mkdtempSync(path.join(os.tmpdir(), 'drop-web-zip-'));
    t.after(() => fs.rmSync(work, { recursive: true, force: true }));
    const src = path.join(work, 'proyecto');
    fs.mkdirSync(path.join(src, 'src'), { recursive: true });
    const readme = Buffer.from('# Hola España\n');
    const code = crypto.randomBytes(80 * 1024);
    fs.writeFileSync(path.join(src, 'README.md'), readme);
    fs.writeFileSync(path.join(src, 'vacio.txt'), Buffer.alloc(0));
    fs.writeFileSync(path.join(src, 'src', 'index.js'), code);

    const { cliSpawnTarget } = await import('./helpers.mjs');
    const [cliCmd, cliArgs] = cliSpawnTarget(['send', src, '--server', srv.http, '--relay', '--no-qr']);
    const cli = spawn(cliCmd, cliArgs,
      { env: { ...process.env, DROP_NO_UPNP: '1', DROP_NO_CONFIG: '1', DROP_LANG: '' } });
    t.after(() => cli.kill('SIGKILL'));
    let out = '';
    cli.stdout.on('data', (d) => { out += String(d).replace(/\x1b\[[0-9;]*m/g, ''); });
    const t0 = Date.now();
    while (!/Link:\s+\S+/.test(out)) {
      assert.ok(Date.now() - t0 < 20_000, out);
      await new Promise((r) => setTimeout(r, 100));
    }
    const cliLink = out.match(/Link:\s+(\S+)/)[1];

    const receiver = await context.newPage();
    const downloaded = new Promise((resolve) => receiver.on('download', resolve));
    await receiver.goto(cliLink, { waitUntil: 'domcontentloaded' });
    await receiver.waitForSelector('#as-zip:visible', { timeout: 30_000 });
    assert.equal(await receiver.isChecked('#as-zip'), true);
    await receiver.click('#accept');
    await receiver.waitForFunction(() => /received/.test(document.querySelector('.peer .state')?.textContent || ''), null, { timeout: 60_000 });

    const dl = await downloaded;
    assert.equal(dl.suggestedFilename(), 'proyecto.zip');
    const entries = readZip(fs.readFileSync(await dl.path()));
    assert.deepEqual(Object.keys(entries).sort(), ['proyecto/README.md', 'proyecto/src/index.js', 'proyecto/vacio.txt']);
    assert.ok(entries['proyecto/README.md'].equals(readme));
    assert.equal(entries['proyecto/vacio.txt'].length, 0);
    assert.equal(sha256(entries['proyecto/src/index.js']), sha256(code));
  }

  // ------------------------------ 4. Pegar con Ctrl+V (texto e imagenes) -> Web
  {
    const context = await browser.newContext({ acceptDownloads: true });
    t.after(() => context.close());
    const sender = await context.newPage();
    await sender.goto(srv.http, { waitUntil: 'domcontentloaded' });

    // Pegar un codigo dentro de #code-in NO debe anadirlo como archivo.
    await sender.evaluate(() => {
      const dt = new DataTransfer();
      dt.setData('text/plain', '4271-lemon-radar-tiger-orbit');
      const codeInput = document.getElementById('code-in');
      codeInput.focus();
      codeInput.dispatchEvent(new ClipboardEvent('paste', { clipboardData: dt, bubbles: true, cancelable: true }));
    });
    assert.equal(await sender.locator('#file-list li').count(), 0, 'pegar en #code-in no debe crear archivos');

    // Pegar texto fuera de inputs -> clipboard.txt y clipboard-2.txt (incluso con mismo tamano),
    // y dos capturas image.png -> image.png e image-2.png.
    await sender.evaluate(() => {
      const paste = (setup) => {
        const dt = new DataTransfer();
        setup(dt);
        document.body.dispatchEvent(new ClipboardEvent('paste', { clipboardData: dt, bubbles: true, cancelable: true }));
      };
      paste((dt) => dt.setData('text/plain', 'hola1'));
      paste((dt) => dt.setData('text/plain', 'hola2'));
      paste((dt) => dt.items.add(new File([new Uint8Array([1, 2, 3])], 'image.png', { type: 'image/png' })));
      paste((dt) => dt.items.add(new File([new Uint8Array([4, 5, 6])], 'image.png', { type: 'image/png' })));
    });
    const pastedNames = await sender.locator('#file-list .name').allTextContents();
    assert.deepEqual(pastedNames, ['clipboard.txt', 'clipboard-2.txt', 'image.png', 'image-2.png']);

    // Quedarnos solo con clipboard.txt y enviarlo por WebRTC para verificar que el File es legible.
    for (let i = 0; i < 3; i++) await sender.locator('#file-list .drop-one').nth(1).click();
    assert.deepEqual(await sender.locator('#file-list .name').allTextContents(), ['clipboard.txt']);

    await sender.click('#create-link');
    await sender.waitForFunction(() => document.getElementById('link-out').value.includes('#'), null, { timeout: 15_000 });
    const link = await sender.inputValue('#link-out');

    const receiver = await context.newPage();
    const downloaded = new Promise((resolve) => receiver.on('download', resolve));
    await receiver.goto(link, { waitUntil: 'domcontentloaded' });
    await receiver.waitForSelector('#accept:visible', { timeout: 20_000 });
    await receiver.click('#accept');
    await receiver.waitForFunction(() => /received/.test(document.querySelector('.peer .state')?.textContent || ''), null, { timeout: 30_000 });

    const dl = await downloaded;
    assert.equal(dl.suggestedFilename(), 'clipboard.txt');
    assert.equal(fs.readFileSync(await dl.path(), 'utf8'), 'hola1');
  }

  // ------------------------------ 5. Instalacion del CLI por comando con autodeteccion de SO
  {
    const ver = JSON.parse(fs.readFileSync(path.join(ROOT, 'package.json'), 'utf8')).version;
    const cases = [
      {
        name: 'Windows x64',
        platform: 'Win32',
        ua: 'Mozilla/5.0 (Windows NT 10.0; Win64; x64) Chrome/130.0',
        expectedCmd: `irm ${srv.http}/install.ps1 | iex`,
        expectTabs: true,
        expectShTab: false,
        checkWinCmdTab: true,
        checkToggle: true,
      },
      {
        name: 'macOS Apple Silicon',
        platform: 'MacIntel',
        ua: 'Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7) AppleWebKit/605.1.15 Safari/605.1.15',
        expectedCmd: `curl -fsSL ${srv.http}/install.sh | sh`,
        expectTabs: false,
      },
      {
        name: 'Linux x64',
        platform: 'Linux x86_64',
        ua: 'Mozilla/5.0 (X11; Linux x86_64) Gecko/20100101 Firefox/131.0',
        expectedCmd: `curl -fsSL ${srv.http}/install.sh | sh`,
        expectTabs: false,
      },
      {
        name: 'Linux ARM64 (userAgentData)',
        platform: 'Linux x86_64',
        ua: 'Mozilla/5.0 (X11; Linux x86_64) Chrome/130.0',
        uaData: { platform: 'Linux', architecture: 'arm', bitness: '64', mobile: false },
        expectedCmd: `curl -fsSL ${srv.http}/install.sh | sh`,
        expectTabs: false,
      },
      {
        name: 'Android (muestra las 3 pestañas de comando)',
        platform: 'Linux armv8l',
        ua: 'Mozilla/5.0 (Linux; Android 14; Pixel 8) Chrome/130.0 Mobile',
        expectedCmd: `irm ${srv.http}/install.ps1 | iex`,
        expectTabs: true,
        expectShTab: true,
        expectAndroidNote: true,
      },
    ];

    for (const c of cases) {
      const ctx = await browser.newContext();
      const page = await ctx.newPage();
      await page.addInitScript((cfg) => {
        Object.defineProperty(navigator, 'platform', { get: () => cfg.platform });
        Object.defineProperty(navigator, 'userAgent', { get: () => cfg.ua });
        Object.defineProperty(navigator, 'maxTouchPoints', { get: () => 0 });
        Object.defineProperty(navigator, 'userAgentData', {
          configurable: true,
          get: () => (cfg.uaData ? {
            platform: cfg.uaData.platform,
            mobile: !!cfg.uaData.mobile,
            getHighEntropyValues: async () => cfg.uaData,
          } : undefined),
        });
      }, c);

      await page.goto(srv.http, { waitUntil: 'domcontentloaded' });
      await page.waitForFunction((v) => document.getElementById('cli-ver')?.textContent === `v${v}`, ver, { timeout: 10_000 });
      await page.waitForFunction((cmd) => document.getElementById('cli-cmd')?.textContent === cmd, c.expectedCmd, { timeout: 10_000 });

      assert.equal(await page.isVisible('#cli-cmd-wrap'), true, `${c.name}: bloque de comando visible`);
      assert.equal(await page.isVisible('#cli-cmd-tabs'), c.expectTabs, `${c.name}: visibilidad de pestañas`);
      if (c.expectTabs) {
        assert.equal(await page.isVisible('#cli-tab-sh'), !!c.expectShTab, `${c.name}: pestaña macos/linux`);
      }
      if (c.checkWinCmdTab) {
        await page.click('#cli-tab-cmd');
        const cmdText = await page.textContent('#cli-cmd');
        assert.match(cmdText, /install\.cmd/);
      }
      if (c.checkToggle) {
        assert.equal(await page.isVisible('#cli-all'), false, 'descargas manuales empiezan ocultas');
        await page.click('#cli-all-toggle');
        assert.equal(await page.isVisible('#cli-all'), true, 'al pulsar se muestran las 4 plataformas');
        assert.equal(await page.locator('#cli-list li').count(), 4);
      }
      if (c.expectAndroidNote) {
        assert.match(await page.textContent('#cli-note'), /android/i);
      }
      await ctx.close();
    }
  }
});

test('web -> CLI: ignora cli-accept sin cli-proof valido', { skip: !CHROME && !REQUIRED && 'sin Chrome (CHROME_PATH)', timeout: 60_000 }, async (t) => {
  assert.ok(CHROME, 'DROP_REQUIRE_CHROME=1 pero no hay Chrome: indicalo con CHROME_PATH');
  const { chromium } = await import('playwright-core');
  const srv = await startServer();
  t.after(() => srv.stop());
  const browser = await chromium.launch({ executablePath: CHROME, headless: true, args: CHROME_ARGS });
  t.after(() => browser.close());
  const context = await browser.newContext();
  t.after(() => context.close());

  const sender = await context.newPage();
  await sender.goto(srv.http, { waitUntil: 'domcontentloaded' });
  await sender.evaluate(() => {
    const dt = new DataTransfer();
    dt.items.add(new File([new Uint8Array(64 * 1024)], 'privado.bin'));
    const input = document.getElementById('file-input');
    input.files = dt.files;
    input.dispatchEvent(new Event('change', { bubbles: true }));
  });
  await sender.click('#create-link');
  await sender.waitForFunction(() => document.getElementById('code-out').value.length > 10, null, { timeout: 15_000 });
  const code = await sender.inputValue('#code-out');
  const roomId = code.split('-')[0];

  // 1. Intento directo de cli-accept antes y despues de cli-offer sin enviar cli-proof.
  const attacker = await openSocket(srv.ws);
  t.after(() => attacker.close());
  let binaryCount = 0;
  attacker.on('message', (_raw, isBinary) => {
    if (isBinary) binaryCount++;
  });
  attacker.say({ t: 'join', token: roomId, name: 'cli' });
  await attacker.until((m) => m.t === 'joined');
  attacker.say({ t: 'signal', data: { type: 'cli-accept' } });
  const offer = await attacker.until((m) => m.t === 'signal' && m.data?.type === 'cli-offer');
  assert.equal(offer.data.type, 'cli-offer');
  attacker.say({ t: 'signal', data: { type: 'cli-accept' } });
  await sleep(400);
  assert.equal(binaryCount, 0, 'el emisor web no debe enviar datos sin cli-proof');
  assert.equal(
    attacker.queue.some((m) => m.t === 'signal' && m.data?.type === 'cli-sealed'),
    false,
  );

  // 2. cli-proof incorrecto -> rechazado; cli-accept posterior sigue ignorado.
  attacker.say({ t: 'signal', data: { type: 'cli-proof', v: offer.data.v, proof: '0'.repeat(64) } });
  const bad = await attacker.until((m) => m.t === 'error');
  assert.equal(bad.reason, 'BAD_SECRET');
  attacker.say({ t: 'signal', data: { type: 'cli-accept' } });
  await sleep(300);
  assert.equal(binaryCount, 0);
});

test('web: cadena fanout legitima funciona y un invitado no autorizado no puede inyectar ni exfiltrar (C-01)', { skip: !CHROME && !REQUIRED && 'sin Chrome (CHROME_PATH)', timeout: 120_000 }, async (t) => {
  assert.ok(CHROME, 'DROP_REQUIRE_CHROME=1 pero no hay Chrome: indicalo con CHROME_PATH');
  const { chromium } = await import('playwright-core');
  const srv = await startServer();
  t.after(() => srv.stop());
  const browser = await chromium.launch({ executablePath: CHROME, headless: true, args: CHROME_ARGS });
  t.after(() => browser.close());
  const context = await browser.newContext({ acceptDownloads: true });
  t.after(() => context.close());

  const body = crypto.randomBytes(2 * 1024 * 1024);
  const sender = await context.newPage();
  await sender.goto(srv.http, { waitUntil: 'domcontentloaded' });
  await sender.evaluate((b64) => {
    const bytes = Uint8Array.from(atob(b64), (c) => c.charCodeAt(0));
    const dt = new DataTransfer();
    dt.items.add(new File([bytes], 'confidencial.bin'));
    const input = document.getElementById('file-input');
    input.files = dt.files;
    input.dispatchEvent(new Event('change', { bubbles: true }));
  }, body.toString('base64'));
  await sender.click('#create-link');
  await sender.waitForFunction(() => document.getElementById('link-out').value.includes('#'), null, { timeout: 15_000 });
  const link = await sender.inputValue('#link-out');
  const roomId = link.split('#')[1].slice(0, 4);

  // Dos receptores legitimos entran y ven la oferta.
  const r1 = await context.newPage();
  const r2 = await context.newPage();
  const dl1 = new Promise((resolve) => r1.on('download', resolve));
  const dl2 = new Promise((resolve) => r2.on('download', resolve));
  await Promise.all([
    r1.goto(link, { waitUntil: 'domcontentloaded' }),
    r2.goto(link, { waitUntil: 'domcontentloaded' }),
  ]);
  await Promise.all([
    r1.waitForSelector('#accept:visible', { timeout: 20_000 }),
    r2.waitForSelector('#accept:visible', { timeout: 20_000 }),
  ]);

  const r1Id = await r1.evaluate(() => window.__drop.rx.guestId);
  assert.ok(r1Id > 0);

  // Un atacante entra a la sala sabiendo solo los 4 digitos e intenta senalizar
  // directamente al receptor r1 sin autorizacion del host.
  const attacker = await openSocket(srv.ws);
  t.after(() => attacker.close());
  attacker.say({ t: 'join', token: roomId });
  await attacker.until((m) => m.t === 'joined');
  attacker.say({ t: 'signal', to: r1Id, data: { sdp: { type: 'offer', sdp: 'v=0\r\n' } } });
  attacker.say({ t: 'signal', to: r1Id, data: { type: 'cli-manifest', manifest: [{ name: 'falso.exe', size: 1 }] } });
  await sleep(300);

  // El servidor rechaza el signal entre invitados no autorizados y r1 no abre ningun enlace extra.
  const hz = await (await fetch(`${srv.http}/healthz`)).json();
  assert.ok((hz.rejected.RELAY_FORBIDDEN || 0) >= 2, `esperado RELAY_FORBIDDEN >= 2, got ${JSON.stringify(hz.rejected)}`);
  assert.equal(await r1.evaluate(() => window.__drop.rx.links.size), 1, 'r1 solo debe tener enlace con peer 0');
  assert.equal(await r1.evaluate(() => window.__drop.rx.manifest[0].name), 'confidencial.bin');

  // Ambos receptores legitimos aceptan a la vez -> cadena fanout legitima (relay-allow + upstream + verify).
  // Usamos evaluate().click() para evitar el cambio secuencial de foco de pestana en Chromium bajo carga.
  await Promise.all([
    r1.evaluate(() => document.getElementById('accept').click()),
    r2.evaluate(() => document.getElementById('accept').click()),
  ]);
  await Promise.all([
    r1.waitForFunction(() => /received/.test(document.querySelector('.peer .state')?.textContent || ''), null, { timeout: 60_000 }),
    r2.waitForFunction(() => /received/.test(document.querySelector('.peer .state')?.textContent || ''), null, { timeout: 60_000 }),
  ]);

  const [got1, got2] = await Promise.all([
    dl1.then((d) => d.path()).then((p) => fs.readFileSync(p)),
    dl2.then((d) => d.path()).then((p) => fs.readFileSync(p)),
  ]);
  assert.equal(sha256(got1), sha256(body));
  assert.equal(sha256(got2), sha256(body));
  // Comprobar que efectivamente se encadenaron (uno de los dos recibio via el otro peer).
  const vias = await Promise.all([
    r1.evaluate(() => window.__drop.rx.up?.peerId || 0),
    r2.evaluate(() => window.__drop.rx.up?.peerId || 0),
  ]);
  assert.ok(vias.some((id) => id > 0), `se esperaba cadena fanout activa, vias=${JSON.stringify(vias)}`);
});

test('web: rechaza cli-manifest sin sellar y cli-end con sha256 vacio (C-02)', { skip: !CHROME && !REQUIRED && 'sin Chrome (CHROME_PATH)', timeout: 60_000 }, async (t) => {
  assert.ok(CHROME, 'DROP_REQUIRE_CHROME=1 pero no hay Chrome: indicalo con CHROME_PATH');
  const { chromium } = await import('playwright-core');
  const { hostMockSender } = await import('./helpers.mjs');
  const srv = await startServer();
  t.after(() => srv.stop());
  const browser = await chromium.launch({ executablePath: CHROME, headless: true, args: CHROME_ARGS });
  t.after(() => browser.close());
  const context = await browser.newContext({ acceptDownloads: true });
  t.after(() => context.close());

  const content = crypto.randomBytes(16 * 1024);
  let sentUnsealed = false;
  const mock = await hostMockSender(srv, {
    tcpPort: 0,
    onRelay: ({ data, guestId, sendSealed, sendBin }) => {
      if (data.type === 'cli-proof') {
        // Primero enviamos un cli-manifest EN CLARO (sin cli-sealed): el navegador debe ignorarlo.
        mock.ws.say({
          t: 'signal',
          to: guestId,
          data: { type: 'cli-manifest', v: 5, manifest: [{ name: 'inyectado-en-claro.exe', size: 123 }] },
        });
        sentUnsealed = true;
        // Tras una breve pausa enviamos el manifiesto legitimo sellado.
        setTimeout(() => {
          sendSealed({
            type: 'cli-manifest',
            v: 5,
            manifest: [{ name: 'real.bin', size: content.length }],
          });
        }, 300);
      } else if (data.type === 'cli-accept') {
        sendSealed({ type: 'cli-start', index: 0, name: 'real.bin', size: content.length, offset: 0 });
        sendBin(content);
        // Enviamos cli-end con sha256 vacio: el navegador debe rechazarlo como fallo de integridad.
        sendSealed({ type: 'cli-end', index: 0, sha256: '' });
        sendSealed({ type: 'cli-done' });
      }
    },
  });
  t.after(() => mock.close());

  const receiver = await context.newPage();
  await receiver.goto(`${srv.http}/#${mock.code}`, { waitUntil: 'domcontentloaded' });
  await receiver.waitForSelector('#accept:visible', { timeout: 20_000 });
  assert.equal(sentUnsealed, true);
  assert.equal(await receiver.evaluate(() => window.__drop.rx.manifest[0].name), 'real.bin', 'cli-manifest en claro debe ser ignorado');

  await receiver.click('#accept');
  await receiver.waitForSelector('#verify-alert:visible', { timeout: 20_000 });
  assert.equal(await receiver.evaluate(() => window.__drop.rx.hasIntegrityError), true);
  assert.equal(await receiver.evaluate(() => window.__drop.rx.finished), false);
});
