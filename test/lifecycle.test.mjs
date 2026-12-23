// --once y --expire: el canal del emisor se cierra solo, sin que nadie pulse
// Ctrl+C. Lanza los CLI como procesos, con su propio servidor de senalizacion.
import test from 'node:test';
import assert from 'node:assert/strict';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import crypto from 'node:crypto';
import { spawn } from 'node:child_process';

import { startServer, cliSpawnTarget } from './helpers.mjs';

const stripAnsi = (s) => s.replace(/\x1b\[[0-9;]*m/g, '');

function runCli(args, { env = {}, stdin = 'ignore' } = {}) {
  const [cmd, cmdArgs] = cliSpawnTarget(args);
  const proc = spawn(cmd, cmdArgs, {
    env: { ...process.env, DROP_NO_UPNP: '1', DROP_NO_CONFIG: '1', DROP_LANG: '', ...env },
    stdio: [stdin, 'pipe', 'pipe'],
  });
  proc.output = '';
  proc.stdout.on('data', (d) => { proc.output += stripAnsi(d.toString()); });
  proc.stderr.on('data', (d) => { proc.output += stripAnsi(d.toString()); });
  proc.waitFor = (re, ms) => new Promise((resolve, reject) => {
    const check = () => {
      const m = proc.output.match(re);
      if (m) { clearInterval(poll); clearTimeout(timer); resolve(m); }
    };
    const poll = setInterval(check, 50);
    const timer = setTimeout(() => {
      clearInterval(poll);
      reject(new Error(`no apareció ${re} en la salida:\n${proc.output}`));
    }, ms);
    check();
  });
  proc.exited = new Promise((resolve) => proc.on('close', (code) => resolve(code)));
  return proc;
}

const withTimeout = (p, ms, what) => Promise.race([
  p,
  new Promise((_, reject) => setTimeout(() => reject(new Error(`${what} no terminó en ${ms} ms`)), ms)),
]);

test('--once cierra el emisor tras la primera descarga completa', { timeout: 60_000 }, async () => {
  const server = await startServer();
  const work = fs.mkdtempSync(path.join(os.tmpdir(), 'drop-once-'));
  const outDir = path.join(work, 'destino');
  fs.mkdirSync(outDir);
  const src = path.join(work, 'uno.bin');
  fs.writeFileSync(src, crypto.randomBytes(256 * 1024));

  const sender = runCli(['send', src, '--server', server.http, '--relay', '--once']);
  let receiver = null;
  try {
    const [, code] = await sender.waitFor(/Code:\s+(\d{4}(?:-[a-z]+){4})/, 20_000);
    await sender.waitFor(/will close after the first download/, 5_000);

    receiver = runCli(['recv', code, '--server', server.http, '--relay', '-o', outDir]);
    assert.equal(await receiver.exited, 0, receiver.output);

    // Sin Ctrl+C: el emisor sale solo, con codigo 0, y lo dice.
    const exitCode = await withTimeout(sender.exited, 15_000, 'el emisor');
    assert.equal(exitCode, 0, sender.output);
    assert.match(sender.output, /Single delivery completed/);
    assert.ok(fs.existsSync(path.join(outDir, 'uno.bin')));
  } finally {
    receiver?.kill('SIGKILL');
    sender.kill('SIGKILL');
    server.stop();
    fs.rmSync(work, { recursive: true, force: true });
  }
});

test('--expire cierra el emisor solo cuando nadie ha descargado', { timeout: 30_000 }, async () => {
  const server = await startServer();
  const work = fs.mkdtempSync(path.join(os.tmpdir(), 'drop-expire-'));
  const src = path.join(work, 'uno.bin');
  fs.writeFileSync(src, 'hola');

  const sender = runCli(['send', src, '--server', server.http, '--relay', '--expire', '2s']);
  try {
    await sender.waitFor(/Code:\s+\d{4}/, 20_000);
    await sender.waitFor(/expires in 2s/, 5_000);
    const t0 = Date.now();
    const exitCode = await withTimeout(sender.exited, 15_000, 'el emisor');
    assert.equal(exitCode, 0, sender.output);
    assert.ok(Date.now() - t0 < 10_000, 'tardó demasiado en caducar');
    assert.match(sender.output, /Channel expired/);
  } finally {
    sender.kill('SIGKILL');
    server.stop();
    fs.rmSync(work, { recursive: true, force: true });
  }
});

test('--expire con una duración mal escrita no abre ningún canal', async () => {
  const proc = runCli(['send', 'package.json', '--expire', 'luego']);
  assert.equal(await proc.exited, 1);
  assert.match(proc.output, /Invalid duration/);
  assert.doesNotMatch(proc.output, /Channel still open/);
});

// ------------------------------------------------- --text / --stdout (#34)

test('--text envía un fragmento y --stdout lo vuelca limpio por la tubería sin crear archivos temporales', { timeout: 60_000 }, async () => {
  const server = await startServer();
  const fakeTmp = fs.mkdtempSync(path.join(os.tmpdir(), 'drop-notmp-'));
  const texto = 'la clave del wifi es: ñandú-2026 ✓\nsegunda línea';
  const sender = runCli(['send', '--text', texto, '--server', server.http, '--relay', '--no-qr'], {
    env: { TMPDIR: fakeTmp, TMP: fakeTmp, TEMP: fakeTmp },
  });
  let receiver = null;
  try {
    const [, code] = await sender.waitFor(/Code:\s+(\d{4}(?:-[a-z]+){4})/, 20_000);
    assert.match(sender.output, /message\.txt|1 file/);
    assert.deepEqual(fs.readdirSync(fakeTmp), [], '--text no debe escribir ningún archivo temporal en disco');

    const [cmd, cmdArgs] = cliSpawnTarget(['recv', code, '--server', server.http, '--relay', '--stdout']);
    receiver = spawn(cmd, cmdArgs, {
      env: { ...process.env, DROP_NO_UPNP: '1' },
      stdio: ['ignore', 'pipe', 'pipe'],
    });
    const out = [];
    let err = '';
    receiver.stdout.on('data', (d) => out.push(d));
    receiver.stderr.on('data', (d) => { err += stripAnsi(d.toString()); });
    const exitCode = await new Promise((resolve) => receiver.on('close', resolve));

    assert.equal(exitCode, 0, err);
    // stdout lleva SOLO el contenido, byte a byte; todo lo demas fue a stderr.
    assert.equal(Buffer.concat(out).toString('utf-8'), texto);
    assert.match(err, /Looking for sender/);
    assert.match(err, /verified/);
  } finally {
    receiver?.kill('SIGKILL');
    sender.kill('SIGKILL');
    server.stop();
    fs.rmSync(fakeTmp, { recursive: true, force: true });
  }
});

// ------------------------------------------------- puerta de confirmación (askPeer)

test('la confirmación "¿Le dejas descargar?" se acepta simplemente con Enter', { timeout: 60_000 }, async () => {
  const server = await startServer();
  const work = fs.mkdtempSync(path.join(os.tmpdir(), 'drop-gate-enter-'));
  const outDir = path.join(work, 'destino');
  fs.mkdirSync(outDir);
  const src = path.join(work, 'uno.bin');
  fs.writeFileSync(src, crypto.randomBytes(64 * 1024));

  const sender = runCli(['send', src, '--server', server.http, '--relay', '--once'], {
    env: { DROP_FORCE_PROMPT: '1' },
    stdin: 'pipe',
  });
  let receiver = null;
  try {
    const [, code] = await sender.waitFor(/Code:\s+(\d{4}(?:-[a-z]+){4})/, 20_000);
    receiver = runCli(['recv', code, '--server', server.http, '--relay', '-o', outDir]);

    await sender.waitFor(/Allow download\? \(Y\/n\):/, 15_000);
    sender.stdin.write('\n');

    await sender.waitFor(/Allowed/, 5_000);
    assert.equal(await receiver.exited, 0, receiver.output);
    assert.equal(await sender.exited, 0, sender.output);
    assert.deepEqual(fs.readFileSync(path.join(outDir, 'uno.bin')), fs.readFileSync(src));
  } finally {
    receiver?.kill('SIGKILL');
    sender.kill('SIGKILL');
    server.stop();
    fs.rmSync(work, { recursive: true, force: true });
  }
});

test('la confirmación "¿Le dejas descargar?" se rechaza con "n"', { timeout: 60_000 }, async () => {
  const server = await startServer();
  const work = fs.mkdtempSync(path.join(os.tmpdir(), 'drop-gate-reject-'));
  const outDir = path.join(work, 'destino');
  fs.mkdirSync(outDir);
  const src = path.join(work, 'uno.bin');
  fs.writeFileSync(src, crypto.randomBytes(64 * 1024));

  const sender = runCli(['send', src, '--server', server.http, '--relay', '--once'], {
    env: { DROP_FORCE_PROMPT: '1' },
    stdin: 'pipe',
  });
  let receiver = null;
  try {
    const [, code] = await sender.waitFor(/Code:\s+(\d{4}(?:-[a-z]+){4})/, 20_000);
    receiver = runCli(['recv', code, '--server', server.http, '--relay', '-o', outDir]);

    await sender.waitFor(/Allow download\? \(Y\/n\):/, 15_000);
    sender.stdin.write('n\n');

    await sender.waitFor(/Denied/, 5_000);
    await withTimeout(receiver.exited, 10_000, 'el receptor');
    assert.notEqual(await receiver.exited, 0);
    assert.ok(!fs.existsSync(path.join(outDir, 'uno.bin')));
  } finally {
    receiver?.kill('SIGKILL');
    sender.kill('SIGKILL');
    server.stop();
    fs.rmSync(work, { recursive: true, force: true });
  }
});

