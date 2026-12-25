/** Status kinds; a core status also encodes the argument position in its upper bits. */
export const STATUS = Object.freeze({ OK: 0, INVALID_INPUT: 1, SIZE_MISMATCH: 2,
  NOT_SYMPLECTIC: 3, PARSE: 4, BUFFER_TOO_SMALL: 5, NULL_POINTER: 6,
  PANIC: 7, UNKNOWN_ERROR: 8, BAD_CALL: 100 });

/** The C error kind is the low byte of the full status. @param {number} code @returns {number} */
export function errorKind(code) { return code & 255; }

/** The C error kind name, including the fallback for unknown kinds. @param {number} code @returns {string} */
export function errorKindName(code) {
  return ['ok', 'invalid_input', 'size_mismatch', 'not_symplectic', 'parse',
    'buffer_too_small', 'null_pointer', 'panic', 'unknown_error'][errorKind(code)] ?? 'unknown';
}

/** An error from the module, including the full C status and core input name. */
export class PauliError extends Error {
  /** @param {number} status @param {string} code @param {string} input @param {string} reason */
  constructor(status, code, input = '', reason = '') {
    super(`${code}${input ? ` (${input})` : ''}${reason ? `: ${reason}` : ''}`);
    this.name = 'PauliError';
    this.status = status;
    this.code = code;
    this.input = input;
    this.reason = reason;
  }
}

/** @typedef {{n: number, phase: number, x: readonly bigint[], z: readonly bigint[]}} Pauli */
/** @typedef {{n: number, bits: readonly bigint[], signs: readonly bigint[]}} Tableau */
/** @typedef {{kind: number, a: number, b: number}} Gate */
/** @typedef {number | bigint} Slot */
// The same table defines each member, ABI name, argument order and result shape.
const MEMBERS = [
  ['words', 'words', 'n', 'number'],
  ['tableauBitsLen', 'tableau_bits_len', 'n', 'number'],
  ['tableauSignsLen', 'tableau_signs_len', 'n', 'number'],
  ['synthesisBound', 'synthesis_bound', 'n', 'number'],
  ['identity', 'identity', 'n', 'pauli'],
  ['letter', 'letter', 'p q', 'number'],
  ['setLetter', 'set_letter', 'p q letter', 'pauli'],
  ['weight', 'weight', 'p', 'number'],
  ['support', 'support', 'p', 'list'],
  ['product', 'product', 'a b', 'pauli'],
  ['symplecticInnerProduct', 'symplectic_inner_product', 'a b', 'number'],
  ['commutes', 'commutes', 'a b', 'boolean'],
  ['applyH', 'apply_h', 't q', 'tableau'],
  ['applyS', 'apply_s', 't q', 'tableau'],
  ['applySDag', 'apply_s_dag', 't q', 'tableau'],
  ['applyX', 'apply_x', 't q', 'tableau'],
  ['applyY', 'apply_y', 't q', 'tableau'],
  ['applyZ', 'apply_z', 't q', 'tableau'],
  ['applyCx', 'apply_cx', 't a b', 'tableau'],
  ['applyCz', 'apply_cz', 't a b', 'tableau'],
  ['applySwap', 'apply_swap', 't a b', 'tableau'],
  ['tableauIdentity', 'tableau_identity', 'n', 'tableau'],
  ['isSymplectic', 'is_symplectic', 'n bits', 'boolean'],
  ['tableauRow', 'tableau_row', 't row', 'pauli'],
  ['applyGate', 'apply_gate', 't gate', 'tableau'],
  ['applyCircuit', 'apply_circuit', 't gates', 'tableau'],
  ['conjugate', 'conjugate', 't p', 'pauli'],
  ['compose', 'compose', 'first second', 'tableau'],
  ['inverse', 'inverse', 't', 'tableau'],
  ['randomClifford', 'random_clifford', 'n slot', 'tableau'],
  ['synthesize', 'synthesize', 't', 'synthesis'],
  ['parsePauli', 'parse_pauli', 'text wordsLen', 'pauli'],
  ['writePauli', 'write_pauli', 'p', 'text'],
  ['parseTableau', 'parse_tableau', 'text bitsLen signsLen', 'tableau'],
  ['writeTableau', 'write_tableau', 't', 'text'],
  ['applySqrtX', 'apply_sqrt_x', 't q', 'tableau'],
  ['applySqrtXDag', 'apply_sqrt_x_dag', 't q', 'tableau'],
  ['applySqrtY', 'apply_sqrt_y', 't q', 'tableau'],
  ['applySqrtYDag', 'apply_sqrt_y_dag', 't q', 'tableau'],
  ['conjugateInverse', 'conjugate_inverse', 't p', 'pauli'],
  ['randomPauli', 'random_pauli', 'n slot', 'pauli'],
  ['randomPauliNonidentity', 'random_pauli_nonidentity', 'n slot', 'pauli'],
  ['applyCy', 'apply_cy', 't a b', 'tableau'],
  ['applyIswap', 'apply_iswap', 't a b', 'tableau'],
  ['applyIswapDag', 'apply_iswap_dag', 't a b', 'tableau'],
  ['applySqrtXx', 'apply_sqrt_xx', 't a b', 'tableau'],
  ['invertCircuit', 'invert_circuit', 'n gates', 'gates'],
  ['cancelInversePairs', 'cancel_inverse_pairs', 'n gates', 'synthesis'],
  ['propagatePauli', 'propagate_pauli', 'gates p', 'pauli'],
  ['propagatePauliBack', 'propagate_pauli_back', 'gates p', 'pauli'],
  ['pauliToZBound', 'pauli_to_z_bound', 'n', 'number'],
  ['pauliToZCircuit', 'pauli_to_z_circuit', 'p', 'target'],
  ['parsePauliSparse', 'parse_pauli_sparse', 'text n wordsLen', 'pauli'],
  ['writePauliSparse', 'write_pauli_sparse', 'p', 'text'],
  ['parsePauliReversed', 'parse_pauli_reversed', 'text wordsLen', 'pauli'],
  ['writePauliReversed', 'write_pauli_reversed', 'p', 'text'],
  ['applySqrtXxDag', 'apply_sqrt_xx_dag', 't a b', 'tableau'],
  ['applySqrtYy', 'apply_sqrt_yy', 't a b', 'tableau'],
  ['applySqrtYyDag', 'apply_sqrt_yy_dag', 't a b', 'tableau'],
  ['applySqrtZz', 'apply_sqrt_zz', 't a b', 'tableau'],
  ['applySqrtZzDag', 'apply_sqrt_zz_dag', 't a b', 'tableau'],
  ['zeroState', 'zero_state', 'n', 'tableau'],
  ['stateWorkLen', 'state_work_len', 'n', 'number'],
  ['canonicalRowsLen', 'canonical_rows_len', 'n', 'number'],
  ['stateApplyGate', 'state_apply_gate', 't gate', 'tableau'],
  ['stateApplyCircuit', 'state_apply_circuit', 't gates', 'tableau'],
  ['measureZ', 'measure_z', 't q randomBit', 'measurement'],
  ['measurePauli', 'measure_pauli', 't p randomBit', 'measurement'],
  ['expectation', 'expectation', 't p', 'number'],
  ['resetZ', 'reset_z', 't q randomBit', 'measurement'],
  ['stabilizerCanonicalForm', 'stabilizer_canonical_form', 't', 'canonical'],
  ['statesEqual', 'states_equal', 'a b', 'boolean'],
];
const decoder = new TextDecoder('utf-8', { fatal: true });
/** @param {any} value @returns {Slot[]} */
function encode(value) {
  if (typeof value === 'string') {
    const bytes = new TextEncoder().encode(value);
    return [bytes.length, ...bytes];
  }
  if (typeof value === 'number') return [value];
  // Typed arrays supply slots; Array.from keeps its existing empty result for DataView.
  if (Array.isArray(value) || ArrayBuffer.isView(value)) return Array.from(/** @type {ArrayLike<Slot>} */ (value));
  if ('x' in value) return [value.n, value.phase, ...value.x, ...value.z];
  if ('bits' in value) return [value.n, ...value.bits, ...value.signs];
  return [value.kind, value.a, value.b];
}

/** The bytes of the pauli.wasm file packaged next to this file: Node reads the file, a browser fetches it.
 * @returns {Promise<ArrayBuffer | ArrayBufferView>}
 */
async function packagedBytes() {
  const url = new URL('pauli.wasm', import.meta.url);
  if (url.protocol === 'file:') {
    // Variable specifiers keep the Node built-ins out of browser bundles and out of the lint types.
    const fsName = 'node:fs/promises', urlName = 'node:url';
    const [{ readFile }, { fileURLToPath }] = await Promise.all([import(fsName), import(urlName)]);
    return readFile(fileURLToPath(url));
  }
  const response = await fetch(url);
  if (!response.ok) throw new Error(`cannot fetch ${url.href}: HTTP ${response.status}`);
  return response.arrayBuffer();
}

/** @param {ArrayBufferView} view @returns {Uint8Array} */
function viewBytes(view) {
  return new Uint8Array(/** @type {ArrayBuffer} */ (view.buffer), view.byteOffset, view.byteLength);
}

/** @param {unknown} value @returns {value is WebAssembly.Module} */
function isModule(value) {
  return value instanceof WebAssembly.Module;
}

/** Load bytes or a compiled module, with no imports from JavaScript packages or network access.
 * With no argument, load the pauli.wasm file packaged next to this file.
 * @param {ArrayBuffer | ArrayBufferView | WebAssembly.Module} [given]
 */
export async function load(given) {
  const source = given ?? await packagedBytes();
  /** @type {WebAssembly.Module} */
  let module;
  if (isModule(source)) {
    module = source;
  } else {
    // WebAssembly.compile requires non-shared storage and validates it at runtime.
    const bytes = /** @type {unknown} */ (source) instanceof ArrayBuffer ? source : viewBytes(/** @type {ArrayBufferView} */ (source));
    module = await WebAssembly.compile(/** @type {BufferSource} */ (bytes));
  }
  const instance = await WebAssembly.instantiate(module, { env: {
    rm_pauli_host_call: () => {
      const bytes = crypto.getRandomValues(new Uint8Array(8));
      return new DataView(bytes.buffer).getFloat64(0, true);
    },
  } });
  const exports = instance.exports;
  const memory = /** @type {WebAssembly.Memory} */ (exports.memory);
  /** @param {string} name @param {...number} args @returns {number} */
  const abi = (name, ...args) => /** @type {Function} */ (exports[`rm_pauli_wasm_${name}`])(...args);
  /** @param {number} ptr @returns {string} */
  const text = (ptr) => {
    const bytes = new Uint8Array(memory.buffer);
    let end = ptr;
    while (bytes[end] !== 0) end++;
    return decoder.decode(bytes.subarray(ptr, end));
  };
  const version = text(abi('version'));
  const functionNames = Object.freeze(Array.from({ length: abi('function_count') },
    (_, i) => text(abi('function_name', i))));
  /** @param {string} name @param {readonly Slot[] | Float64Array} args @returns {Float64Array} */
  const call = (name, args) => {
    const index = functionNames.indexOf(name);
    if (index < 0) throw new PauliError(STATUS.BAD_CALL, 'bad_call', '', 'unknown function name');
    if (args.length > 16777216) throw new PauliError(STATUS.BAD_CALL, 'bad_call', '', 'argument list too long');
    const ptr = abi('args', args.length);
    if (!ptr) throw new PauliError(STATUS.BAD_CALL, 'bad_call', '', 'argument allocation failed');
    const view = new DataView(memory.buffer);
    if (args instanceof Float64Array) {
      new Uint8Array(memory.buffer, ptr, args.byteLength).set(new Uint8Array(args.buffer, args.byteOffset, args.byteLength));
    } else args.forEach((value, i) => {
      if (typeof value === 'bigint') view.setBigUint64(ptr + i * 8, value, true);
      else view.setFloat64(ptr + i * 8, value, true);
    });
    const status = abi('call', index);
    if (status) {
      const detail = abi('error_ptr');
      const code = text(abi('status_name', status));
      throw new PauliError(status, code, text(detail + 48), text(detail + 80));
    }
    const result = abi('result_ptr');
    const length = abi('result_len');
    return new Float64Array(memory.buffer.slice(result, result + length * 8));
  };
  /** @param {string} shape @param {Float64Array} values @returns {any} */
  const decode = (shape, values) => {
    const view = new DataView(values.buffer, values.byteOffset, values.byteLength);
    /** @param {number} start @param {number} end */
    const words = (start, end) => Object.freeze(Array.from({ length: end - start },
      (_, i) => view.getBigUint64((start + i) * 8, true)));
    /** @param {number} start */
    const gates = (start) => Object.freeze(Array.from({ length: (values.length - start) / 3 },
      (_, i) => Object.freeze({ kind: values[start + i * 3], a: values[start + i * 3 + 1], b: values[start + i * 3 + 2] })));
    switch (shape) {
      case 'number': return values[0];
      case 'boolean': return values[0] !== 0;
      case 'text': return decoder.decode(Uint8Array.from(values));
      case 'pauli': {
        const len = call('words', [values[0]])[0];
        return Object.freeze({ n: values[0], phase: values[1], x: words(2, 2 + len), z: words(2 + len, values.length) });
      }
      case 'tableau': {
        const len = call('tableau_bits_len', [values[0]])[0];
        return Object.freeze({ n: values[0], bits: words(1, 1 + len), signs: words(1 + len, values.length) });
      }
      case 'measurement': {
        const len = call('tableau_bits_len', [values[2]])[0];
        const state = Object.freeze({ n: values[2], bits: words(3, 3 + len), signs: words(3 + len, values.length) });
        return Object.freeze({ outcome: values[0] !== 0, random: values[1] !== 0, state });
      }
      case 'canonical': {
        const n = values[0];
        const len = call('canonical_rows_len', [n])[0];
        return Object.freeze({ n, rows: words(1, 1 + len), signs: words(1 + len, values.length) });
      }
      case 'gates': return gates(0);
      case 'synthesis': return Object.freeze({ count: values[0], gates: gates(1) });
      case 'target': return Object.freeze({ count: values[0], target: values[1], gates: gates(2) });
      default: return Object.freeze(Array.from(values));
    }
  };
  /** @type {Record<string, Function>} */
  const f64 = { call };
  for (const [member, name, names, shape] of MEMBERS) {
    /** @param {...any} args */
    f64[member] = (...args) => {
      if (args.length !== names.split(' ').length) throw new PauliError(STATUS.BAD_CALL, 'bad_call', '', 'wrong number of arguments');
      const slots = args.flatMap((value, i) => names.split(' ')[i] === 'gates'
        ? [value.length, ...value.flatMap(encode)] : encode(value));
      return decode(shape, call(name, slots));
    };
  }
  return Object.freeze({ version, exports, functionNames, f64: Object.freeze(f64) });
}
