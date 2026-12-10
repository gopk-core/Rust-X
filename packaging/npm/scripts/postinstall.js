const fs = require('fs');
const path = require('path');
const key = `${process.platform}-${process.arch}`;
const bin = process.platform === 'win32' ? 'rustx.exe' : 'rustx';
const exe = path.join(__dirname, '..', 'vendor', key, bin);
if (fs.existsSync(exe)) {
  try { fs.chmodSync(exe, 0o755); } catch {}
  console.log(`rustx: 已准备 ${key}`);
} else {
  console.log(`rustx: 当前平台 ${key} 未内置二进制，请使用系统发行包`);
}
