// Only import a compiled, same-origin module chosen by the server.
const tag = document.querySelector('head script[data-adaptive-wasm]');
if (!tag) throw new Error('Reaxt adaptive loader metadata is missing');
const supported = typeof WebAssembly === 'object' &&
  WebAssembly.validate(new Uint8Array([0,97,115,109,1,0,0,0]));
const wasm = tag.dataset.adaptiveWasm;
const fallback = tag.dataset.adaptiveJs;
const valid = entry => /^\/[a-zA-Z0-9_./-]+\.m?js$/.test(entry || '') &&
  !entry.includes('//') && !entry.includes('..');
if (supported && valid(wasm)) {
  try { await import(wasm); }
  catch (error) {
    if (!valid(fallback)) throw error;
    await import(fallback);
  }
} else if (valid(fallback)) {
  await import(fallback);
}
