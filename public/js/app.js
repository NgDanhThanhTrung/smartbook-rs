import { hooks, loadAll } from './store.js';
import { toast } from './ui.js';
import { paintBell } from './notifications.js';

/* side-effect modules: gắn listeners + router */
import './theme.js';
import './nav.js';
import './notifications.js';
import './search.js';
import './router.js';
import './actions.js';

/* hooks cho store.js */
hooks.toast = toast;
hooks.paintBell = paintBell;

/* flow animation */
let flowI = 0;
setInterval(() => {
  const li = document.querySelectorAll('.flow li');
  if (li.length) { flowI = (flowI + 1) % li.length; li.forEach((e, i) => e.classList.toggle('on', i == flowI)); }
}, 1300);

/* init */
if (!location.hash) location.hash = '#/dash';
loadAll();
