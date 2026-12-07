// The head adds an independently flagged maintenance mark to each logo.
function logo(marked, { opacity = 1, overlay = false, disabled = false } = {}) {
  return { marked, opacity, overlay, disabled };
}

function ordinary({ layout, method, marked }) {
  if (method === 'unavailable') {
    return logo(marked, { opacity: 0.2, disabled: true });
  }
  if (layout === 'row') {
    return logo(marked, { opacity: method === 'maintenance' ? 0.5 : 1, disabled: method === 'maintenance' });
  }
  return logo(marked, { overlay: method === 'maintenance', disabled: method === 'maintenance' });
}

function linked({ layout, method, marked }) {
  if (layout === 'inactive') {
    return logo(marked, { opacity: 0.2, disabled: true });
  }
  return logo(marked, { opacity: method === 'maintenance' ? 0.5 : 1, disabled: method === 'maintenance' });
}

export function selectPayout(state) {
  if (state.kind === 'ordinary' && ['single', 'summary', 'row'].includes(state.layout)) {
    return ordinary(state);
  }
  if (state.kind === 'linked' && state.layout === 'inactive' && state.method === 'unavailable') {
    return linked(state);
  }
  if (state.kind === 'linked' && state.layout === 'active' && ['ready', 'maintenance'].includes(state.method)) {
    return linked(state);
  }
  return null;
}

export function inspectVisual(view) {
  if (!view) return null;
  return {
    logoOpacity: view.opacity * (view.marked ? 0.3 : 1),
    badgeOpacity: view.marked ? view.opacity : null,
    badgeVisible: view.marked && !view.overlay,
    disabled: view.disabled,
  };
}
