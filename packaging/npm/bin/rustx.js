#!/usr/bin/env node
const { spawn } = require('child_process');
const path = require('path');
const key = `${process.platform}-${process.arch}`;
const bin = process.platform === 'win32' ? 'rustx.exe' : 'rustx';
const exe = path.join(__dirname, '..', 'vendor', key, bin);
const child = spawn(exe, process.argv.slice(2), { stdio: 'inherit' });
child.on('error', (e) => {
  console.error(`rustx: 找不到 ${key} 平台二进制（${e.message}）`);
  console.error('可改用 deb / pkg.tar.zst / tar.gz 发行包');
  process.exit(1);
});
child.on('exit', (code) => process.exit(code ?? 0));
