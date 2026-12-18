/** Tauri v2-shaped invoke API backed by an injected IPC/RPC transport. */
export function createTauriV2Compat(allowlist, transport) {
  if (!Array.isArray(allowlist) || allowlist.length === 0) {
    throw new TypeError('allowlist must be a non-empty array of command names');
  }
  if (!transport || typeof transport.invoke !== 'function') {
    throw new Error('an IPC/RPC transport with invoke(command, args) is required');
  }

  const commands = new Set();
  for (const command of allowlist) {
    if (typeof command !== 'string' || !/^[A-Za-z][A-Za-z0-9_]{0,127}$/.test(command)) {
      throw new TypeError('allowlist contains an invalid command name');
    }
    if (commands.has(command)) throw new TypeError('allowlist contains a duplicate command');
    commands.add(command);
  }

  return Object.freeze({
    invoke(command, args = {}) {
      if (!commands.has(command)) return Promise.reject(new Error('command is not allowlisted'));
      if (!args || typeof args !== 'object' || Array.isArray(args)) {
        return Promise.reject(new TypeError('command arguments must be an object'));
      }
      return Promise.resolve().then(() => transport.invoke(command, args));
    },
  });
}
