import assert from 'node:assert/strict';
import { test } from 'node:test';
import { createReaxtConnectTransport, createTauriV2Compat } from '../src/tauri.mjs';

test('matches the Tauri v2 invoke shape over an injected transport', async () => {
  const calls = [];
  const compat = createTauriV2Compat(['save_draft'], {
    invoke: async (command, args) => { calls.push([command, args]); return 'ok'; },
  });
  assert.equal(await compat.invoke('save_draft', { id: 7 }), 'ok');
  assert.deepEqual(calls, [['save_draft', { id: 7 }]]);
  assert.equal(Object.isFrozen(compat), true);
});

test('rejects missing transport, non-allowlisted commands and malformed args', async () => {
  assert.throws(() => createTauriV2Compat(['read']), /transport/);
  assert.throws(() => createTauriV2Compat(['bad-name'], { invoke() {} }), /invalid command/);
  assert.throws(() => createTauriV2Compat(['read', 'read'], { invoke() {} }), /duplicate/);
  const compat = createTauriV2Compat(['read'], { invoke() {} });
  await assert.rejects(compat.invoke('delete_all'), /not allowlisted/);
  await assert.rejects(compat.invoke('read', []), /must be an object/);
});

test('runs from ordinary same-origin web through an explicit Connect method map', async () => {
  let request;
  const transport = createReaxtConnectTransport({
    saveDraft: { service: 'drafts.DraftService', method: 'Save' },
  }, {
    baseUrl: '/rpc',
    headers: { 'x-reaxt': 'spoofed' },
    fetch: async (url, init) => {
      request = { url, init };
      return { ok: true, status: 200, text: async () => '{"saved":true}' };
    },
  });
  const compat = createTauriV2Compat(['saveDraft'], transport);
  assert.deepEqual(await compat.invoke('saveDraft', { id: 'draft-42' }), { saved: true });
  assert.equal(request.url, '/rpc/drafts.DraftService/Save');
  assert.equal(request.init.method, 'POST');
  assert.equal(request.init.credentials, 'same-origin');
  assert.equal(request.init.headers['x-reaxt'], '1');
  assert.equal(request.init.headers['content-type'], 'application/json');
  assert.equal(request.init.body, '{"id":"draft-42"}');
});

test('rejects unmapped routes and oversized or invalid Connect responses', async () => {
  const transport = createReaxtConnectTransport({ read: { service: 'notes.Service', method: 'Read' } }, {
    fetch: async () => ({ ok: true, status: 200, text: async () => 'x'.repeat(8) }),
    maxResponseBytes: 4,
  });
  await assert.rejects(transport.invoke('delete', {}), /not mapped/);
  await assert.rejects(transport.invoke('read', {}), /size limit/);
  assert.throws(() => createReaxtConnectTransport({ save: { service: '../bad', method: 'Save' } }), /invalid service/);
});
