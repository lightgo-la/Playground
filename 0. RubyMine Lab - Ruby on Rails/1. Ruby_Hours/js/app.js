/*
 * Copyright 2026 yhlee
 * SPDX-License-Identifier: Apache-2.0
 */
(() => {
  const root = document.documentElement;
  const $ = (selector) => document.querySelector(selector);

  /* ---------- Light outside the window ---------- */

  const timeOfDay = (date) => {
    const hour = date.getHours();
    if (hour >= 5 && hour < 11) return 'morning';
    if (hour >= 11 && hour < 17) return 'afternoon';
    if (hour >= 17 && hour < 20) return 'evening';
    return 'night';
  };

  const updateLight = () => {
    const picked = $('input[name="time"]:checked').value;
    root.dataset.time = picked === 'now' ? timeOfDay(new Date()) : picked;
  };

  /* ---------- Open sign, read from the hours list ---------- */

  const toMinutes = (clock) => {
    const [hours, minutes] = clock.split(':').map(Number);
    return hours * 60 + minutes;
  };

  const hoursFor = (day) =>
    [...document.querySelectorAll('#hours [data-days]')].find((row) =>
      row.dataset.days.split(' ').includes(String(day)));

  const updateStatus = () => {
    const now = new Date();
    const minutes = now.getHours() * 60 + now.getMinutes();
    const today = hoursFor(now.getDay());

    document.querySelectorAll('#hours [data-days]').forEach((row) => {
      row.classList.toggle('is-today', row === today);
    });

    let text = 'Closed today';
    if (today && minutes < toMinutes(today.dataset.open)) {
      text = `Opens at ${today.dataset.open}`;
    } else if (today && minutes < toMinutes(today.dataset.close)) {
      text = `Open until ${today.dataset.close}`;
    } else {
      const tomorrow = hoursFor((now.getDay() + 1) % 7);
      if (tomorrow) text = `Closed. Opens tomorrow at ${tomorrow.dataset.open}`;
    }

    const status = $('#status');
    if (status.textContent !== text) status.textContent = text;
    status.hidden = false;
  };

  /* ---------- The drink on the table ---------- */

  const serve = (input) => {
    const row = input.closest('.drink');
    const layers = input.dataset.layers.split(',').map((layer) => layer.trim().split(' '));

    // The tallest layer is drawn first, so the markup order runs from top to bottom.
    const rects = [...document.querySelectorAll('#glass .layer')].reverse();
    rects.forEach((rect, index) => {
      const [colour, height] = layers[index];
      rect.style.fill = colour;
      rect.style.transform = `scaleY(${height / 100})`;
    });

    $('#glass').classList.toggle('is-iced', 'iced' in input.dataset);
    $('#ticket-name').textContent = row.querySelector('.name').textContent;
    $('#ticket-price').textContent = row.querySelector('.price').textContent;
    $('#ticket-note').textContent = input.dataset.note;
  };

  document.addEventListener('change', ({ target }) => {
    if (target.name === 'time') updateLight();
    if (target.name === 'drink') serve(target);
  });

  const tick = () => {
    updateLight();
    updateStatus();
  };

  // Browsers may restore an earlier choice on reload, so read the form instead of assuming defaults.
  const restore = () => {
    tick();
    serve($('input[name="drink"]:checked'));
  };

  restore();
  window.addEventListener('pageshow', restore);
  setInterval(tick, 30 * 1000);
})();
