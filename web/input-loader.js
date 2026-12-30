import { bind, initSync } from './flieder_input.js';
import bytes from './flieder_input_bg.wasm';

const bindings = new WeakMap();

function attach(root, picker) {
    if (typeof WebAssembly === 'undefined') return null;
    try {
        initSync({ module: bytes });
        return bind(root, picker);
    } catch (error) {
        console.warn('Flieder input could not start. Keeping desktop sizes.', error);
        return null;
    }
}

function fliederInput(root, picker) {
    bindings.get(root)?.();
    const handle = attach(root, picker);
    const select = () => { root.dataset.density = picker.value; };
    if (!handle) picker?.addEventListener('change', select);
    function disconnect() {
        if (bindings.get(root) !== disconnect) return;
        bindings.delete(root);
        handle?.free();
        if (!handle) picker?.removeEventListener('change', select);
    }
    bindings.set(root, disconnect);
    return disconnect;
}

globalThis.fliederInput = fliederInput;
