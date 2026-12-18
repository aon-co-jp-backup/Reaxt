import assert from 'node:assert/strict';
import { test } from 'node:test';
import { createTauriV2Compat } from '../src/tauri.mjs';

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
