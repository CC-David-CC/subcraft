import * as bindings from './subcraft.js';

window.subcraftWebOS = new URLSearchParams(location.search).has('webos');
const loading = document.getElementById('loading');
function fail(message) {
  loading.dataset.startError = '';
  loading.textContent = message;
}

if (!navigator.gpu) {
  fail('SubCraft needs a browser with WebGPU.');
} else {
  if (!window.subcraftWebOS) {
    window.addEventListener('beforeunload', event => {
      if (window.subcraftUnsaved) {
        event.preventDefault();
        event.returnValue = '';
      }
    });
  }
  try {
    await bindings.default();
    window.wasmBindings = bindings;
    const started = performance.now();
    const wake = () => {
      if (bindings.workspace_ready()) loading.remove();
      else if (performance.now() - started < 85000) requestAnimationFrame(wake);
      else fail('SubCraft could not start. Check that WebGPU is available.');
    };
    requestAnimationFrame(wake);
  } catch (error) {
    fail(error.message || 'SubCraft could not start.');
    console.error(error);
  }
}
