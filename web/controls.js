// Bind virtual controls to the same inputs as the keyboard. Each layout
// lists the bottom, left and top face buttons, in that order.
const layouts = {
  demo: [['Return to menu', 'Enter']],
  launcher: [['Play', 'Enter'], ['About', 'ContextMenu']],
  about: [['Next', 'ArrowRight'], ['Section', 'Tab'], ['Privacy', 'KeyP']],
  scores: [['OK', 'Enter']],
  cards: [['Select', 'Click'], ['Draw', 'Space'], ['Undo', 'KeyZ']],
  paused: [['Select', 'Enter']],
  'board-paused': [['Select', 'Enter']],
  shooter: [['Fire', 'Space']],
  climb: [['Jump', 'Space']],
  crossing: [['Start', 'Space']],
  volt: [['Right', 'Space'], ['Left', 'KeyZ'], ['Pulse', 'KeyC']],
  tables: [['Choose', 'Space']],
  pinball: [['Launch', 'Space'], ['Left', 'ShiftLeft'], ['Right', 'ShiftRight']],
  prism: [['Serve', 'Space']],
  flight: [['Fire', 'Space']],
  coil: [['Boost', 'Space']],
  golf: [['Putt', 'Space']],
  'golf-menu': [['Select', 'Space']],
  reef: [['Reveal', 'Space'], ['Flag', 'KeyF']],
};
const preference = 'tinyarcade:joystick';
const clamp = (x, min, max) => Math.max(min, Math.min(max, x));

export function installControls(canvas, setInputDevices) {
  const controls = document.querySelector('#controls');
  const settings = document.querySelector('#settings');
  const dialog = document.querySelector('#controller-settings');
  const toggle = document.querySelector('#show-pad');
  const status = document.querySelector('#connection');
  const pad = document.querySelector('#pad');
  const stick = document.querySelector('#stick');
  const knob = stick.querySelector('span');
  const cursor = document.querySelector('#pad-cursor');
  const buttons = ['main', 'second', 'third', 'back'].map(name =>
    document.querySelector('[data-action="' + name + '"]'));
  // iPadOS can request desktop sites and identify itself as a Mac.
  // A touchscreen alone also matches Windows laptops and Chromebooks.
  const mobile = navigator.userAgentData?.mobile ||
    /Android|iPhone|iPad|iPod|Mobile/i.test(navigator.userAgent) ||
    (navigator.platform === 'MacIntel' && navigator.maxTouchPoints > 1);
  const mobileTouch = mobile && navigator.maxTouchPoints > 0;
  toggle.parentElement.hidden = !mobile;
  toggle.checked = mobile;
  try {
    toggle.checked = mobile && localStorage.getItem(preference) !== 'off';
  } catch {}
  canvas.focus({preventScroll:true});
  let mode, codes, mapping;
  let connected = '';
  let unavailable = !navigator.getGamepads;
  let stickId, originX, originY, radius, stickX = 0, stickY = 0, cursorX = .5, cursorY = .5;
  let previous = 0, waitForRelease = false;
  const sources = new Map();
  let held = new Set();

  function display() {
    setInputDevices(!!connected, mobileTouch);
    canvas.setAttribute('aria-label', mode !== 'launcher' ? 'Tiny Arcade' :
      connected ? 'Tiny Arcade. Choose with the stick or D-pad and press A to play.' :
      mobileTouch ? 'Tiny Arcade. Tap a game to play.' :
      'Tiny Arcade. Choose with the arrow keys and press Enter to play.');
    controls.hidden = !mobile && !connected;
    pad.hidden = !mobile || !toggle.checked ||
      ['demo', 'launcher', 'about', 'cards', 'reef', 'board-paused', 'paused', 'scores'].includes(mode);
    controls.classList.toggle('compact', pad.hidden);
    document.body.classList.toggle('pad-on', !pad.hidden);
    document.querySelector('#bindings').hidden = !connected;
    settings.classList.toggle('connected', !!connected);
    status.textContent = connected ? 'Connected · ' + connected :
      unavailable ? 'Gamepad input is unavailable in this browser.' : 'No controller detected';
  }

  function point() {
    const box = canvas.getBoundingClientRect();
    const clientX = box.left + cursorX * box.width;
    const clientY = box.top + cursorY * box.height;
    cursor.style.left = clientX + 'px';
    cursor.style.top = clientY + 'px';
    cursor.hidden = false;
    return {clientX, clientY};
  }

  function send(code, down) {
    if (code === 'Click') {
      canvas.dispatchEvent(new PointerEvent(down ? 'pointerdown' : 'pointerup', {
        ...point(), pointerType: 'touch', pointerId: 100000, buttons: down ? 1 : 0,
      }));
      return;
    }
    const key = code === 'ContextMenu' ? 'Unidentified' :
      code === 'Space' ? ' ' : code.startsWith('Key') ? code.slice(3).toLowerCase() : code;
    canvas.dispatchEvent(new KeyboardEvent(down ? 'keydown' : 'keyup',
      {code, key, bubbles: true, cancelable: true}));
  }

  // Releasing one finger must not cancel another finger or controller
  // holding the same direction.
  function setInput(source, keys) {
    if (!keys.length && !sources.has(source) && !held.size) return;
    if (keys.length) sources.set(source, keys);
    else sources.delete(source);
    const next = new Set(Array.from(sources.values()).flat());
    if (held.size === next.size && [...held].every(code => next.has(code))) return;
    for (const code of held) if (!next.has(code)) send(code, false);
    for (const code of next) if (!held.has(code)) send(code, true);
    held = next;
    buttons.forEach((button, i) => button.classList.toggle('held', held.has(codes[i])));
  }

  function reset() {
    sources.clear();
    setInput('stick', []);
    stickId = undefined;
    stickX = stickY = 0;
    knob.style.transform = '';
    cursor.hidden = true;
    waitForRelease = true;
  }

  function layout() {
    const name = canvas.dataset.controls || 'launcher';
    if (name === mode) { display(); return; }
    if (mode) reset();
    mode = name;
    display();
    const actions = layouts[mode];
    codes = actions.map(action => action[1]);
    if (!['demo', 'launcher', 'board-paused'].includes(mode)) codes[3] = 'Escape';
    const start = ['paused','board-paused'].includes(mode) ? 'KeyP' :
      mode === 'launcher' ? 'Enter' : 'Escape';
    // Standard gamepad order: A/B/X/Y, shoulders, triggers, Select, Start.
    const hasScores = ['shooter', 'climb', 'crossing', 'prism', 'pinball', 'tables', 'volt', 'flight', 'coil', 'cards'].includes(mode);
    const select = hasScores ? 'KeyL' : undefined;
    mapping = [codes[0], 'Escape', codes[1], codes[2], codes[1], codes[0],
      codes[1], codes[0], select, start];
    if (mode === 'pinball') mapping[5] = mapping[7] = codes[2];
    buttons.forEach((button, i) => {
      // Puddle Dash uses the on-canvas Start button and only needs movement during play.
      button.hidden = !codes[i] || (mode === 'crossing' && i === 0);
      button.textContent = i < 3 ? actions[i]?.[0] :
        mode === 'paused' ? 'Arcade' : ['about','scores'].includes(mode) ? 'Back' : 'Pause';
    });
    buttons[0].classList.toggle('solo', actions.length === 1);
    document.querySelector('#bindings').textContent = actions.map(([name], i) =>
      ['A', 'X', 'Y'][i] + ' · ' + name).join('    ') + '\nB · Back    Start · Pause / resume';
  }
  layout();
  new MutationObserver(layout).observe(canvas, {attributes:true, attributeFilter:['data-controls']});

  function openSettings() {
    reset();
    dialog.showModal();
  }
  settings.addEventListener('click', openSettings);
  toggle.addEventListener('change', () => {
    try { localStorage.setItem(preference, toggle.checked ? 'on' : 'off'); } catch {}
    display();
  });
  dialog.addEventListener('close', () => { reset(); canvas.focus(); });
  controls.addEventListener('contextmenu', event => event.preventDefault());
  canvas.addEventListener('pointerdown', e => { if (e.isTrusted) cursor.hidden = true; });
  window.addEventListener('blur', reset);
  window.addEventListener('pagehide', reset);
  window.addEventListener('resize', reset);
  document.addEventListener('visibilitychange', reset);

  function capture(element, event) {
    event.preventDefault();
    canvas.focus({preventScroll:true});
    element.setPointerCapture(event.pointerId);
  }

  buttons.forEach((button, i) => {
    button.addEventListener('pointerdown', e => {
      capture(button, e);
      setInput(e.pointerId, [codes[i]]);
    });
    button.addEventListener('lostpointercapture', e => setInput(e.pointerId, []));
    button.addEventListener('click', e => {
      if (e.detail === 0 && !e.pointerType && codes[i]) {
        canvas.focus();
        send(codes[i], true);
        send(codes[i], false);
      }
    });
  });

  const stickThreshold = .10;
  function directions(x, y, deadZone = stickThreshold) {
    if (mode === 'cards' || Math.hypot(x,y) < deadZone) return [];
    const keys = [];
    const cardinal = ['launcher','about','scores','reef','coil','crossing','paused','board-paused'].includes(mode);
    const threshold = cardinal ? 1 : .45;
    if (Math.abs(x) >= Math.abs(y) * threshold) keys.push(x < 0 ? 'ArrowLeft' : 'ArrowRight');
    if (Math.abs(y) > Math.abs(x) * threshold) keys.push(y < 0 ? 'ArrowUp' : 'ArrowDown');
    return keys;
  }

  function move(e) {
    if (e.pointerId !== stickId) return;
    const dx = e.clientX - originX;
    const dy = e.clientY - originY;
    const distance = Math.max(radius, Math.hypot(dx,dy));
    // Keep the logical center within one throw, even on long swipes.
    // The visible base stays put so it never covers the playfield.
    if (distance > radius) {
      originX = e.clientX - dx * radius / distance;
      originY = e.clientY - dy * radius / distance;
    }
    stickX = dx / distance;
    stickY = dy / distance;
    knob.style.transform = 'translate(' + stickX * radius + 'px,' + stickY * radius + 'px)';
    // Start at 10% of travel, then allow a little jitter before stopping.
    const deadZone = sources.has('stick') ? .06 : stickThreshold;
    setInput('stick', directions(stickX, stickY, deadZone));
  }
  stick.addEventListener('pointerdown', e => {
    if (stickId !== undefined) return;
    capture(stick,e);
    const box = stick.getBoundingClientRect();
    radius = box.width * .25;
    originX = box.left + box.width / 2;
    originY = box.top + box.height / 2;
    // Calibrate on the knob. Keep outer-ring taps immediately directional.
    if (Math.hypot(e.clientX - originX, e.clientY - originY) <= radius) {
      originX = e.clientX;
      originY = e.clientY;
    }
    stickId = e.pointerId;
    move(e);
  });
  stick.addEventListener('pointermove', move);
  stick.addEventListener('lostpointercapture', e => {
    if (e.pointerId !== stickId) return;
    stickId = undefined;
    stickX = stickY = 0;
    knob.style.transform = '';
    setInput('stick', []);
  });

  function gamepads() {
    if (unavailable) return [];
    try {
      return Array.from(navigator.getGamepads());
    } catch {
      // An embedding page may forbid gamepad access.
      unavailable = true;
      display();
      return [];
    }
  }

  function frame(now) {
    requestAnimationFrame(frame);
    const dt = Math.min((now - previous) / 1000, .05);
    previous = now;
    const pads = gamepads();
    const device = pads.find(g => g?.connected);
    if ((device?.id || '') !== connected) {
      setInput('gamepad', []);
      connected = device?.id || '';
      waitForRelease = false;
      display();
    }
    const active = !document.hidden && !dialog.open && document.hasFocus();
    if (!active) return;
    let x = 0, y = 0;
    if (device) {
      const pressed = n => !!device.buttons[n]?.pressed;
      x = Number(pressed(15)) - Number(pressed(14)) || device.axes[0] || 0;
      y = Number(pressed(13)) - Number(pressed(12)) || device.axes[1] || 0;
      if (waitForRelease) {
        if (!device.buttons.some(b => b.pressed) && Math.hypot(x,y) <= stickThreshold) waitForRelease = false;
        else x = y = 0;
      }
      if (mode === 'demo') {
        const wake = !waitForRelease && (device.buttons.some(b => b.pressed) || Math.hypot(x,y) > stickThreshold);
        setInput('gamepad', wake ? ['Enter'] : []);
        return;
      }
      const keys = directions(x,y);
      mapping.forEach((code, n) => { if (!waitForRelease && code && pressed(n)) keys.push(code); });
      if (keys.length || sources.has('gamepad')) setInput('gamepad',keys);
    }
    if (mode === 'cards' && Math.hypot(x+stickX,y+stickY) > stickThreshold) {
      cursorX = clamp(cursorX + (x+stickX)*dt*.65, 0, 1);
      cursorY = clamp(cursorY + (y+stickY)*dt*.975, 0, 1);
      point();
    }
  }
  // Poll on desktop too. Devices can already be paired when the page opens.
  requestAnimationFrame(frame);
}
