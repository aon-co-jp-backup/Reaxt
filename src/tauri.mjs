/** Tauri v2-shaped invoke API backed by an injected IPC/RPC transport. */
const COMMAND = /^[A-Za-z][A-Za-z0-9_]{0,127}$/;
const SERVICE = /^[A-Za-z][A-Za-z0-9_.]{0,127}$/;

/**
 * Build a same-origin transport over Reaxt's registered Connect-style unary methods.
 * `routes` is an explicit command-to-method map, never derived from user input.
 */
export function createReaxtConnectTransport(routes, options = {}) {
  if (!routes || typeof routes !== 'object' || Array.isArray(routes)) {
    throw new TypeError('routes must map command names to service/method pairs');
  }
  const routeMap = new Map();
  for (const [command, target] of Object.entries(routes)) {
    if (!COMMAND.test(command) || !target || typeof target !== 'object') {
      throw new TypeError('routes contains an invalid command mapping');
    }
    const { service, method } = target;
    if (typeof service !== 'string' || !SERVICE.test(service) ||
        typeof method !== 'string' || !COMMAND.test(method)) {
      throw new TypeError('routes contains an invalid service or method');
    }
    routeMap.set(command, Object.freeze({ service, method }));
  }
  if (!routeMap.size) throw new TypeError('routes must not be empty');

  const base = (options.baseUrl ?? '').replace(/\/$/, '');
  if (typeof base !== 'string' || base.startsWith('//') || /[?#]/.test(base)) {
    throw new TypeError('baseUrl must be a same-origin path or origin');
  }
  if (/^https?:\/\//i.test(base) && globalThis.location &&
      new URL(base).origin !== globalThis.location.origin) {
    throw new TypeError('web transport must use the current origin');
  }
  const fetcher = options.fetch ?? globalThis.fetch?.bind(globalThis);
  if (typeof fetcher !== 'function') throw new Error('fetch is required for web transport');
  const headers = options.headers ?? {};
  const maxResponseBytes = options.maxResponseBytes ?? (1 << 20);

  return Object.freeze({
    async invoke(command, args = {}) {
      const target = routeMap.get(command);
      if (!target) throw new Error('command is not mapped to a Connect method');
      const body = JSON.stringify(args);
      if (typeof body !== 'string' || new TextEncoder().encode(body).byteLength > (1 << 20)) {
        throw new TypeError('command arguments exceed the size limit');
      }
      const response = await fetcher(`${base}/${target.service}/${target.method}`, {
        method: 'POST',
        credentials: 'same-origin',
        headers: {
          ...headers,
          'content-type': 'application/json',
          'x-reaxt': '1',
        },
        body,
      });
      const text = await response.text();
      if (new TextEncoder().encode(text).byteLength > maxResponseBytes) {
        throw new Error('Connect response exceeds the size limit');
      }
      let result;
      try { result = text ? JSON.parse(text) : null; }
      catch { throw new Error(`Connect returned invalid JSON (${response.status})`); }
      if (!response.ok) {
        const error = new Error(result?.message ?? `Connect request failed (${response.status})`);
        error.status = response.status;
        error.code = result?.code ?? 'unknown';
        throw error;
      }
      return result;
    },
  });
}

export function createTauriV2Compat(allowlist, transport) {
  if (!Array.isArray(allowlist) || allowlist.length === 0) {
    throw new TypeError('allowlist must be a non-empty array of command names');
  }
  if (!transport || typeof transport.invoke !== 'function') {
    throw new Error('an IPC/RPC transport with invoke(command, args) is required');
  }

  const commands = new Set();
  for (const command of allowlist) {
    if (typeof command !== 'string' || !COMMAND.test(command)) {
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
