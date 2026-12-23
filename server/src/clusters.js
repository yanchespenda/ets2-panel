// The digital instrument cluster of each truck brand, drawn after photos of the
// real screens. The electric series have their own. Every cluster has a drawing (SVG, 844x344) and a function that
// moves it. In here angles are degrees clockwise from the top.
//
// No `?.` or `??`: the WebView of an old phone may not know them.
(function () {
  'use strict';
  const clamp = (v, lo, hi) => Math.max(lo, Math.min(hi, v));
  const list = (from, to, step) => {
    const all = [];
    for (let v = from; v <= to; v += step) all.push(v);
    return all;
  };
  const at = (cx, cy, r, deg) => {
    const a = deg * Math.PI / 180;
    return [(cx + r * Math.sin(a)).toFixed(1), (cy - r * Math.cos(a)).toFixed(1)];
  };
  const arc = (cx, cy, r, from, to) =>
    'M' + at(cx, cy, r, from) + 'A' + r + ' ' + r + ' 0 ' + (Math.abs(to - from) > 180 ? 1 : 0) + ' ' + (to > from ? 1 : 0) + ' ' + at(cx, cy, r, to);

  // Drawing. `more` is any extra attributes; data-r names a part that moves.
  const path = (d, color, width, more) => '<path d="' + d + '" fill="none" stroke="' + color + '" stroke-width="' + width + '" ' + (more || '') + '/>';
  const area = (d, fill, more) => '<path d="' + d + '" fill="' + fill + '" ' + (more || '') + '/>';
  const label = (x, y, size, content, more) => '<text x="' + x + '" y="' + y + '" font-size="' + size + '" ' + (more || '') + '>' + content + '</text>';
  const live = (name, x, y, size, more) => label(x, y, size, '', 'data-r="' + name + '" ' + (more || ''));
  /** A line of which only the first part shows; see `fill`. */
  const meter = (name, d, color, width, more) => path(d, color, width, 'pathLength="1000" stroke-dasharray="0 2000" data-r="' + name + '" ' + (more || ''));
  const MID = 'text-anchor="middle"', END = 'text-anchor="end"', BOLD = 'font-weight="600"', DIM = 'opacity=".6"';
  const SIGN = (x, y, r) => '<g data-r="sign"><circle cx="' + x + '" cy="' + y + '" r="' + r + '" fill="#fff" stroke="#E02020" stroke-width="' + r * 0.24 + '"/>' +
    live('limit', x, y + r * 0.34, r * 0.95, MID + ' font-weight="700" fill="#111"') + '</g>';
  const gradient = (id, stops, more) => '<linearGradient id="' + id + '" ' + (more || '') + '>' +
    stops.map((s) => '<stop offset="' + s[0] + '" stop-color="' + s[1] + '" stop-opacity="' + (s.length > 2 ? s[2] : 1) + '"/>').join('') + '</linearGradient>';
  const glow = (id, color) => '<radialGradient id="' + id + '"><stop offset="0" stop-color="' + color + '"/><stop offset="1" stop-color="' + color + '" stop-opacity="0"/></radialGradient>';
  const DOWN = 'x1="0" y1="0" x2="0" y2="1"';

  const PUMP = 'M2 14V3a1 1 0 011-1h6a1 1 0 011 1v11zM1 14h10M4 4.500h4v3H4zM10 7h2v4.500a1 1 0 002 0V6l-2.5-2.5';
  const DROP = 'M8 2c3 4 4.5 6 4.5 8.200a4.5 4.5 0 01-9 0C3.5 8 5 6 8 2z';
  const HEAT = 'M7 9V3a1.5 1.5 0 013 0v6a3 3 0 11-3 0zM10 4h3M10 6.500h3M1 13c1.5 0 1.5 1 3 1';
  const BRAKE = 'M4 8a4 4 0 108 0a4 4 0 10-8 0M2.5 3a7.5 7.5 0 000 10M13.5 3a7.5 7.5 0 010 10';
  const CLOCK = 'M2 8a6 6 0 1012 0a6 6 0 10-12 0M8 4.500V8l2.5 1.5';
  const icon = (shape, x, y, size, color) => '<g transform="translate(' + x + ' ' + y + ') scale(' + size / 16 + ')">' + path(shape, color, 1.4, 'stroke-linecap="round" stroke-linejoin="round"') + '</g>';

  // The wide slanted letters of DAF.
  const wide = (x, y, size, content, anchor, more) => '<g transform="translate(' + x + ' ' + y + ') skewX(-12) scale(1.3 1)">' + label(0, 0, size, content, 'text-anchor="' + anchor + '" ' + BOLD + ' ' + (more || '')) + '</g>';
  const BATTERY = 'M1.5 5h13v8h-13zM4 5V3M12 5V3M4 9h3M9.5 9h3M11 7.500v3';

  // Moving. Each remembers what it last set, as most of it does not change.
  function parts(svg) {
    const found = {};
    svg.querySelectorAll('[data-r]').forEach((el) => { found[el.getAttribute('data-r')] = { el, last: {} }; });
    const set = (name, key, value) => {
      const part = found[name];
      if (part.last[key] === value) return;
      part.last[key] = value;
      if (key === 'text') part.el.textContent = value; else part.el.setAttribute(key, value);
    };
    return {
      set,
      text: (name, value) => set(name, 'text', String(value)),
      show: (name, on) => set(name, 'visibility', on ? 'inherit' : 'hidden'),
      fill: (name, part) => set(name, 'stroke-dasharray', (1000 * clamp(part, 0, 1)).toFixed(1) + ' 2000'),
      turn: (name, deg, cx, cy) => set(name, 'transform', 'rotate(' + deg.toFixed(2) + ' ' + cx + ' ' + cy + ')'),
      /** A point on a path, `part` of the way along. */
      along: (name, part) => { const el = found[name].el; return el.getPointAtLength(el.getTotalLength() * clamp(part, 0, 1)); }
    };
  }

  function common(p, v) {
    p.text('speed', Math.round(v.speed));
    p.text('gear', v.gear);
    p.show('sign', v.limit > 0);
    p.text('limit', v.limit);
  }

  // ------------------------------------------------------------------- Scania
  // Smart Dash: two leaning scales that fill with green, the speed between them.
  const scania = (function () {
    const MAX = 120, RPM = 2500, TOP = 96, FOOT = 296, LEAN = 34;
    const y = (part) => FOOT - (FOOT - TOP) * part;
    const left = (part) => 292 - LEAN * part, right = (part) => 552 + LEAN * part;
    const line = (x) => 'M' + x(0) + ' ' + y(0) + 'L' + x(1) + ' ' + y(1);
    const tick = (x, out, part) => path('M' + x(part) + ' ' + y(part) + 'h' + out, '#7C8A90', 1.5);
    const air = (i, name) => '<circle cx="42" cy="' + (150 + i * 40) + '" r="10" fill="none" stroke="#C9D3D6" stroke-width="1.5"/>' +
      label(42, 154.5 + i * 40, 12, i + 1, MID) + path('M66 ' + (150 + i * 40) + 'h130', '#26343A', 4) + meter(name, 'M66 ' + (150 + i * 40) + 'h130', '#2FD0B5', 4);
    return {
      svg: '<defs>' + gradient('sc-l', [[0, '#17B79C', 0], [1, '#17B79C', 0.55]]) + gradient('sc-r', [[0, '#17B79C', 0.55], [1, '#17B79C', 0]]) + '</defs>' +
        air(0, 'air1') + air(1, 'air2') + icon(HEAT, 33, 221, 18, '#C9D3D6') + path('M66 230h130', '#26343A', 4) + meter('water', 'M66 230h130', '#2FD0B5', 4) +
        area('', 'url(#sc-l)', 'data-r="speedarea"') + area('', 'url(#sc-r)', 'data-r="rpmarea"') +
        path(line(left), '#3A474C', 3) + path(line(right), '#3A474C', 3) +
        list(0, MAX, 10).map((s) => tick(left, s % 20 ? 5 : 9, s / MAX)).join('') +
        list(0, 25, 2.5).map((s) => tick(right, s % 5 ? -5 : -9, s / 25)).join('') +
        meter('speedline', line(left), '#35E0C2', 4) + meter('rpmline', line(right), '#35E0C2', 4) +
        path('M0 0h26', '#35E0C2', 3, 'data-r="speedtip"') + path('M0 0h-26', '#35E0C2', 3, 'data-r="rpmtip"') +
        list(0, MAX, 20).map((s) => label(left(s / MAX) + 16, y(s / MAX) + 5.5, 16, s)).join('') +
        list(0, 25, 5).map((s) => label(right(s / 25) - 16, y(s / 25) + 5.5, 16, s, END)).join('') +
        label(306, 318, 11, 'km/h', DIM) + label(538, 318, 11, 'x100 rpm', END + ' ' + DIM) +
        live('speed', 422, 92, 74, MID + ' font-weight="500"') + label(478, 62, 13, 'km/h', DIM) +
        live('mode', 478, 90, 16, 'fill="#2FD0B5"') + live('gear', 494, 90, 22, BOLD) +
        path('M388 176L352 288M456 176L492 288', '#D7E0E2', 3) + path('M422 184v16M422 214v22M422 252v30', '#5B686D', 2) + SIGN(422, 144, 20) +
        '<g data-r="cc">' + label(422, 306, 13, 'SET', MID + ' fill="#2FD0B5"') + live('cruise', 422, 326, 20, MID + ' fill="#2FD0B5" ' + BOLD) + '</g>' +
        icon(DROP, 640, 128, 18, '#C9D3D6') + live('use', 668, 142, 15) + icon(PUMP, 640, 168, 18, '#C9D3D6') + live('range', 668, 182, 15) +
        path('M640 200h150', '#26343A', 4) + meter('fuel', 'M640 200h150', '#2FD0B5', 4) +
        label(640, 236, 13, 'AdBlue', 'fill="#C9D3D6"') + path('M640 248h150', '#26343A', 4) + meter('adblue', 'M640 248h150', '#4AA8FF', 4) +
        live('clock', 32, 326, 16) + live('odo', 812, 326, 16, END),
      draw: (p, v) => {
        const s = clamp(v.needle / MAX, 0, 1), r = clamp(v.rpm / RPM, 0, 1);
        common(p, v);
        p.fill('speedline', s); p.fill('rpmline', r);
        const wedge = (x, part, out) => 'M' + x(0) + ' ' + y(0) + 'L' + x(part) + ' ' + y(part) + 'h' + out + 'L' + (x(0) + out) + ' ' + y(0) + 'z';
        p.set('speedarea', 'd', wedge(left, s, -40)); p.set('rpmarea', 'd', wedge(right, r, 40));
        p.set('speedtip', 'transform', 'translate(' + (left(s) - 13) + ' ' + y(s) + ')');
        p.set('rpmtip', 'transform', 'translate(' + (right(r) + 13) + ' ' + y(r) + ')');
        p.fill('air1', v.bar / 12); p.fill('air2', v.bar / 12); p.fill('water', v.water / 120);
        p.fill('fuel', v.fuel); p.fill('adblue', v.adblue);
        p.text('mode', v.auto ? 'A' : ''); p.text('use', v.use + ' l/100km'); p.text('range', v.range + ' km');
        p.show('cc', v.cruise > 0); p.text('cruise', v.cruise);
        p.text('clock', v.clock); p.text('odo', v.odo + ' km');
      }
    };
  })();

  // -------------------------------------------------------------------- Volvo
  // One big round scale with 70 at the top, and the engine speed on a line in it.
  const volvo = (function () {
    const X = 422, Y = 196, R = 168;
    // Below 20 the scale is squeezed together, as on the real one.
    const angle = (s) => s < 20 ? -116 + s * 0.8 : -100 + (Math.min(s, 124) - 20) * 2;
    const rpmX = (r) => 336 + clamp(r, 0, 25) * 6.9;
    const row = (i, shape, name) => icon(shape, 44, 126 + i * 44, 20, '#AEB9BC') + live(name, 76, 142 + i * 44, 17);
    return {
      svg: '<defs>' + gradient('vo-bg', [[0, '#20383C'], [0.5, '#0C1719'], [1, '#05090A']]) + gradient('vo-in', [[0, '#17383A'], [1, '#060B0C']], DOWN) +
        '<clipPath id="vo-clip"><rect width="844" height="344"/></clipPath></defs>' +
        '<rect width="844" height="344" fill="url(#vo-bg)" opacity=".55"/><g clip-path="url(#vo-clip)">' +
        '<circle cx="' + X + '" cy="' + Y + '" r="' + R + '" fill="url(#vo-in)" opacity=".8"/>' + path(arc(X, Y, R, -116, 116), '#4B6165', 2) +
        path(arc(X, Y, R + 9, -122, -62), '#24383A', 6) + meter('fuel', arc(X, Y, R + 9, -122, -62), '#8FD9C6', 6) +
        path(arc(X, Y, R + 9, 122, 62), '#1C2C40', 6) + meter('adblue', arc(X, Y, R + 9, 122, 62), '#3E8BFF', 6) +
        list(10, 120, 5).map((s) => path('M' + at(X, Y, R - 3, angle(s)) + 'L' + at(X, Y, R - (s % 10 ? 9 : 16), angle(s)), '#C8D4D6', s % 10 ? 1 : 2)).join('') +
        list(20, 120, 10).map((s) => { const c = at(X, Y, R - 38, angle(s)); return label(c[0], Number(c[1]) + 7, 20, s, MID); }).join('') +
        path('M' + X + ' ' + (Y - R + 2) + 'v38', '#FF3B30', 5, 'data-r="needle"') +
        area('M0 0l-7 -12h14z', '#6BE38C', 'data-r="set"') +
        live('speed', X, 164, 64, MID + ' font-weight="500"') + label(X, 184, 13, 'km/h', MID + ' ' + DIM) +
        '<g transform="translate(-68 6)">' + SIGN(X, 212, 17) + '</g>' +
        '<g data-r="cc">' + live('cruise', X + 68, 225, 22, MID + ' fill="#6BE38C" ' + BOLD) + label(X + 68, 240, 11, 'SET', MID + ' fill="#6BE38C"') + '</g>' +
        live('mode', X - 6, 238, 18, END + ' fill="#AEB9BC"') + live('gear', X + 2, 240, 28, BOLD) +
        path('M336 276h172.5', '#8FA0A3', 2) + path('M' + rpmX(9) + ' 279.500h' + (rpmX(14) - rpmX(9)), '#3FBF6B', 4) + path('M' + rpmX(21) + ' 279.500h' + (rpmX(25) - rpmX(21)), '#D8352B', 4) +
        list(0, 25, 1).map((r) => path('M' + rpmX(r) + ' 276v' + (r % 5 ? -5 : -10), '#C8D4D6', 1.5)).join('') +
        list(0, 25, 5).map((r) => label(rpmX(r), 302, 15, r, MID)).join('') + label(X, 322, 11, 'x100 rpm', MID + ' ' + DIM) +
        path('M0 262v24', '#FF3B30', 5, 'data-r="rpm"') + '</g>' +
        icon(PUMP, 218, 292, 20, '#8FD9C6') + label(616, 308, 13, 'AdBlue', 'fill="#6FA8FF"') +
        live('clock', 44, 60, 20) + row(0, DROP, 'use') + row(1, PUMP, 'range') + row(2, HEAT, 'water') + live('odo', 44, 308, 15, 'fill="#AEB9BC"') +
        [1, 2].map((n) => icon(BRAKE, 664, 70 + n * 50, 20, '#AEB9BC') + label(690, 85 + n * 50, 14, n) + path('M706 ' + (81 + n * 50) + 'h94', '#2B3B3E', 3) +
          path('M0 ' + (74 + n * 50) + 'v14', '#6FE0C6', 4, 'data-r="air' + n + '"')).join('') + live('bar', 800, 212, 15, END + ' fill="#AEB9BC"'),
      draw: (p, v) => {
        common(p, v);
        p.turn('needle', angle(v.needle), X, Y);
        p.set('rpm', 'transform', 'translate(' + rpmX(v.rpm / 100).toFixed(1) + ' 0)');
        p.fill('fuel', v.fuel); p.fill('adblue', v.adblue);
        p.show('cc', v.cruise > 0); p.text('cruise', v.cruise); p.show('set', v.cruise > 0);
        const mark = at(X, Y, R, angle(v.cruise));
        p.set('set', 'transform', 'translate(' + mark + ') rotate(' + angle(v.cruise) + ')');
        p.text('mode', v.auto ? 'A' : ''); p.text('clock', v.clock);
        p.text('use', v.use + ' l/100km'); p.text('range', v.range + ' km'); p.text('water', v.water + ' °C'); p.text('odo', v.odo + ' km');
        [1, 2].forEach((n) => p.set('air' + n, 'transform', 'translate(' + (706 + 94 * clamp(v.bar / 12, 0, 1)).toFixed(1) + ' 0)'));
        p.text('bar', v.bar.toFixed(1) + ' bar');
      }
    };
  })();

  // ---------------------------------------------------------------------- DAF
  // The scales follow the edge of the screen and fill with a blue band. Wide
  // slanted digits.
  const daf = (function () {
    const LEFT = 'M392 292H190C120 292 84 262 66 206L48 126', RIGHT = 'M452 292H654C724 292 760 262 778 206L796 126';
    const IN_L = 'M392 262H200C146 262 118 240 102 198L82 126', IN_R = 'M452 262H644C698 262 726 240 742 198L762 126';
    return {
      svg: '<defs>' + gradient('da-l', [[0, '#1C7FE0'], [1, '#0B3F86']]) + gradient('da-r', [[0, '#0B3F86'], [1, '#1C7FE0']]) + gradient('da-t', [[0, '#1D8CFF', 0.15], [1, '#3BA2FF']]) + gradient('da-u', [[0, '#3BA2FF'], [1, '#1D8CFF', 0.15]]) +
        '</defs>' +
        path('M400 312H176C98 312 60 276 42 214L22 118C16 64 50 34 104 30H296L322 44H522L548 30H740C794 34 828 64 822 118L802 214C784 276 746 312 668 312H444', '#7FA9CF', 2, 'opacity=".55"') +
        path(LEFT, '#0E1C2C', 26) + path(RIGHT, '#0E1C2C', 26) +
        meter('speedband', LEFT, 'url(#da-l)', 26) + meter('rpmband', RIGHT, 'url(#da-r)', 26) +
        path(LEFT, '#000', 0, 'data-r="speedpath"') + path(RIGHT, '#000', 0, 'data-r="rpmpath"') + path(IN_L, '#000', 0, 'data-r="speedin"') + path(IN_R, '#000', 0, 'data-r="rpmin"') +
        '<g data-r="speedlabels"></g><g data-r="rpmlabels"></g>' +
        path('M0 -15V15', '#EAF4FF', 4, 'data-r="speedtip"') + path('M0 -15V15', '#EAF4FF', 4, 'data-r="rpmtip"') +
        path('M54 96C56 68 78 52 112 50H262', '#12243A', 12) + meter('water', 'M54 96C56 68 78 52 112 50H262', '#2E95FF', 12) + icon(HEAT, 34, 96, 18, '#BFD6EC') +
        path('M790 96C788 68 766 52 732 50H582', '#12243A', 12) + meter('fuel', 'M790 96C788 68 766 52 732 50H582', '#2E95FF', 12) + icon(PUMP, 792, 96, 18, '#BFD6EC') +
        wide(222, 158, 68, '', 'middle', 'data-r="speed"') + wide(222, 180, 12, 'KM/H', 'middle', DIM) +
        '<g data-r="cc">' + wide(222, 214, 20, '', 'middle', 'data-r="cruise" fill="#4AE08A"') + '</g>' +
        wide(622, 158, 60, '', 'middle', 'data-r="gear"') + wide(622, 180, 12, '', 'middle', DIM + ' data-r="mode"') +
        wide(622, 214, 13, '', 'middle', 'data-r="use"') + wide(622, 236, 10, 'x100 RPM', 'middle', DIM) +
        wide(422, 36, 14, '', 'middle', 'data-r="clock"') +
        path('M392 118L346 238M452 118L498 238', '#4E7FAE', 3) + path('M422 122v18M422 156v26M422 200v34', '#38536E', 2) + SIGN(422, 86, 21) +
        wide(600, 334, 12, '', 'middle', 'data-r="odo"') + wide(422, 334, 12, '', 'middle', 'data-r="range"') +
        label(162, 334, 11, 'ADBLUE', DIM) + path('M212 330h90', '#12243A', 5) + meter('adblue', 'M212 330h90', '#2E95FF', 5),
      ready: (p, svg) => {
        const scale = (name, from, to, step, line, inner) => {
          const group = svg.querySelector('[data-r=' + name + ']');
          group.innerHTML = list(from, to, step).map((v) => {
            const part = (v - from) / (to - from), a = p.along(line, part), b = p.along(inner, part);
            const x = b.x + (b.x - a.x) * 0.7, y = b.y + (b.y - a.y) * 0.05 + 5;
            return path('M' + a.x + ' ' + a.y + 'L' + (a.x + (b.x - a.x) * 0.7) + ' ' + (a.y + (b.y - a.y) * 0.7), '#5E7F9E', 1.5) + wide(x, y - 2, 16, v, 'middle');
          }).join('');
        };
        scale('speedlabels', 0, 120, 20, 'speedpath', 'speedin');
        scale('rpmlabels', 0, 25, 5, 'rpmpath', 'rpmin');
      },
      draw: (p, v) => {
        common(p, v);
        [['speed', v.needle / 120], ['rpm', v.rpm / 2500]].forEach((scale) => {
          const part = clamp(scale[1], 0, 1), a = p.along(scale[0] + 'path', part), b = p.along(scale[0] + 'in', part);
          p.fill(scale[0] + 'band', part);
          p.set(scale[0] + 'tip', 'transform', 'translate(' + a.x.toFixed(1) + ' ' + a.y.toFixed(1) + ') rotate(' + (Math.atan2(b.y - a.y, b.x - a.x) * 180 / Math.PI + 90).toFixed(1) + ')');
        });
        p.fill('water', v.water / 120); p.fill('fuel', v.fuel); p.fill('adblue', v.adblue);
        p.show('cc', v.cruise > 0); p.text('cruise', 'SET ' + v.cruise);
        p.text('mode', v.auto ? 'AUTO' : 'MANUAL'); p.text('use', v.use + ' L/100KM');
        p.text('clock', v.clock); p.text('odo', v.odo + ' KM'); p.text('range', 'RANGE ' + v.range + ' KM');
      }
    };
  })();

  // ---------------------------------------------------------------------- MAN
  // Rounded scales at both sides that start at the bottom, with short needles.
  const man = (function () {
    const LX = 176, RX = 668, Y = 164, A = 134, B = 140;
    // The rounded outline: how far it is from the middle at an angle.
    const reach = (deg) => {
      const a = deg * Math.PI / 180;
      return Math.pow(Math.pow(Math.abs(Math.sin(a)) / A, 2.7) + Math.pow(Math.abs(Math.cos(a)) / B, 2.7), -1 / 2.7);
    };
    const on = (x, deg, inside) => at(x, Y, reach(deg) - inside, deg);
    const outline = (x, from, to, inside) => 'M' + list(Math.min(from, to), Math.max(from, to), 3).map((d) => on(x, d, inside)).join('L');
    const speed = (s) => 180 + clamp(s, 0, 125) * 1.5, rpm = (r) => 180 - clamp(r, 0, 31) * 6;
    const ticks = (x, angle, values, major, color) => values.map((v) => path('M' + on(x, angle(v), 2) + 'L' + on(x, angle(v), v % major ? 9 : 15), color(v), v % major ? 1.2 : 2.2)).join('');
    const names = (x, angle, values) => values.map((v) => { const c = on(x, angle(v), 32); return label(c[0], Number(c[1]) + 6, 17, v, MID); }).join('');
    const needle = (name) => '<g data-r="' + name + '">' + path('M0 0V46', '#FF2A2A', 5) + '</g>';
    const white = () => '#E8EDF0';
    return {
      svg: '<defs>' + gradient('ma-bg', [[0, '#101C26'], [1, '#060A0E']], DOWN) + gradient('ma-road', [[0, '#4A86BE', 0.1], [1, '#4A86BE', 0.75]], DOWN) + '</defs>' +
        '<rect width="844" height="344" fill="url(#ma-bg)"/>' +
        path(outline(LX, 180, 372, 0), '#E8EDF0', 2.5) + path(outline(RX, -12, 180, 0), '#E8EDF0', 2.5) + path(outline(RX, -6, 30, 3), '#FF2A2A', 6) +
        ticks(LX, speed, list(0, 120, 5), 10, white) + ticks(RX, rpm, list(0, 30, 1), 5, (v) => v >= 25 ? '#FF4A4A' : '#E8EDF0') +
        names(LX, speed, list(20, 120, 20)) + names(RX, rpm, list(5, 30, 5)) +
        '<ellipse cx="' + LX + '" cy="' + Y + '" rx="62" ry="52" fill="#0A1118" stroke="#42515E" stroke-width="1.5"/><ellipse cx="' + RX + '" cy="' + Y + '" rx="62" ry="52" fill="#0A1118" stroke="#42515E" stroke-width="1.5"/>' +
        live('speed', LX, 178, 54, MID + ' font-weight="500"') + label(LX, 200, 12, 'km/h', MID + ' ' + DIM) +
        live('gear', RX - 8, 180, 48, MID + ' font-weight="500"') + live('mode', RX + 36, 178, 20, MID) + label(RX - 30, 296, 11, 'x100', DIM) +
        needle('speedneedle') + needle('rpmneedle') +
        live('clock', 330, 40, 17) + SIGN(422, 42, 20) + live('watertext', 514, 40, 17, END) +
        path('M330 70h184', '#2C3A46', 1.5) +
        icon(DROP, 326, 92, 18, '#B9C6D0') + live('use', 350, 106, 15) + icon(PUMP, 326, 122, 18, '#B9C6D0') + live('range', 350, 136, 15) + icon(BRAKE, 326, 152, 18, '#B9C6D0') + live('bar', 350, 166, 15) +
        area('M462 92h30l26 104h-82z', 'url(#ma-road)') + path('M455 92L426 200M499 92L528 200', '#DCE6EE', 2.5) + path('M430 126h94M424 158h106', '#0B141C', 5) +
        '<g data-r="cc">' + path(arc(422, 262, 27, -120, 120), '#5B6B78', 2.5) + meter('ccarc', arc(422, 262, 27, -120, 120), '#4AE08A', 4) + live('cruise', 422, 269, 20, MID + ' ' + BOLD) + '</g>' +
        live('odo', 330, 316, 13, 'fill="#B9C6D0" ' + END) + icon(PUMP, 338, 303, 16, '#E8EDF0') + path('M358 312h62', '#26323C', 7) + meter('fuel', 'M358 312h62', '#E8EDF0', 7) +
        label(430, 316, 11, 'AdBlue', 'fill="#58B0FF"') + path('M474 312h54', '#26323C', 7) + meter('adblue', 'M474 312h54', '#58B0FF', 7),
      draw: (p, v) => {
        common(p, v);
        const point = (name, x, deg) => p.set(name, 'transform', 'translate(' + on(x, deg, 4) + ') rotate(' + deg.toFixed(2) + ')');
        point('speedneedle', LX, speed(v.needle)); point('rpmneedle', RX, rpm(v.rpm / 100));
        p.text('mode', v.auto ? 'A' : 'M'); p.text('clock', v.clock); p.text('watertext', v.water + ' °C');
        p.text('use', v.use + ' l'); p.text('range', v.range + ' km'); p.text('bar', v.bar.toFixed(1) + ' bar'); p.text('odo', v.odo + ' km');
        p.show('cc', v.cruise > 0); p.text('cruise', v.cruise); p.fill('ccarc', v.cruise / 120);
        p.fill('fuel', v.fuel); p.fill('adblue', v.adblue);
      }
    };
  })();

  // ----------------------------------------------------------------- Mercedes
  // Two round dials with a metal ring and an orange needle around the digits.
  const mercedes = (function () {
    const LX = 172, RX = 672, Y = 170, R = 158, IN = 80;
    const speed = (s) => -120 + clamp(s, 0, 125) * 2, rpm = (r) => -120 + clamp(r, 0, 30.5) * 8;
    const dial = (x, id) => '<circle cx="' + x + '" cy="' + Y + '" r="' + R + '" fill="url(#mb-face)" stroke="url(#mb-ring)" stroke-width="6"/>' +
      list(-120, 120, 8).map((d) => path('M' + at(x, Y, IN + 12, d) + 'L' + at(x, Y, R - 26, d), '#2F6F86', 1, 'opacity=".28"')).join('') + '<g data-r="' + id + '"></g>';
    const names = (x, angle, values) => values.map((v) => { const c = at(x, Y, R - 40, angle(v)); return label(c[0], Number(c[1]) + 8, 22, v, MID + ' font-weight="500"'); }).join('');
    const ticks = (x, angle, values, major) => values.map((v) => path('M' + at(x, Y, R - 5, angle(v)) + 'L' + at(x, Y, R - (v % major ? 10 : 15), angle(v)), '#D8E2E8', v % major ? 1 : 2)).join('');
    const needle = (name, x) => '<g data-r="' + name + '">' + path('M' + x + ' ' + (Y - IN) + 'V' + (Y - R + 8), 'url(#mb-needle)', 5) +
      path(arc(x, Y, IN, -28, 28), '#FF5A1F', 4, 'opacity=".55"') + '</g><circle cx="' + x + '" cy="' + Y + '" r="' + (IN - 2) + '" fill="#030507"/>';
    const tank = (name, x, color) => path(arc(x, Y, R - 24, 210, 150), '#2A3942', 5) + meter(name, arc(x, Y, R - 24, 210, 150), color, 5) +
      label(x - 74, Y + 116, 13, 0, MID) + label(x + 74, Y + 116, 13, 1, MID);
    return {
      svg: '<defs>' + gradient('mb-ring', [[0, '#F2F6F8'], [0.45, '#6E7C85'], [1, '#2B343A']], DOWN) + '<radialGradient id="mb-face"><stop offset=".5" stop-color="#02060A"/><stop offset=".8" stop-color="#0A2530"/><stop offset="1" stop-color="#03080C"/></radialGradient>' +
        '<linearGradient id="mb-needle" gradientUnits="userSpaceOnUse" x1="0" y1="' + (Y - IN) + '" x2="0" y2="' + (Y - R) + '"><stop offset="0" stop-color="#FF3A1A"/><stop offset="1" stop-color="#FFA24A"/></linearGradient>' +
        gradient('mb-sky', [[0, '#02050A'], [1, '#1E5E8C']], DOWN) + gradient('mb-land', [[0, '#123A5C'], [1, '#02050A']], DOWN) + gradient('mb-road', [[0, '#C98A4A', 0.8], [1, '#C98A4A', 0]], DOWN) + '</defs>' +
        '<rect x="172" y="40" width="500" height="120" fill="url(#mb-sky)"/><rect x="172" y="160" width="500" height="150" fill="url(#mb-land)"/>' +
        area('M398 162h48l62 128H336z', 'url(#mb-road)', 'opacity=".5"') + path('M396 162L330 292M448 162L514 292', '#BFE3FF', 3) + path('M422 166v14M422 194v22M422 234v34', '#7FB2D6', 2) +
        dial(LX, 'x') + dial(RX, 'y') + ticks(LX, speed, list(0, 120, 5), 10) + ticks(RX, rpm, list(0, 30, 1), 5) +
        '<g data-r="cc">' + meter('ccarc', arc(LX, Y, R - 3, -120, 120), '#39D353', 7) + '</g>' +
        path(arc(RX, Y, R - 10, rpm(10), rpm(16)), '#39D353', 9) + path(arc(RX, Y, R - 10, rpm(27), rpm(30)), '#E0322B', 9) +
        names(LX, speed, list(0, 120, 20)) + names(RX, rpm, list(0, 30, 5)) + needle('speedneedle', LX) + needle('rpmneedle', RX) +
        area('M0 -4l-8 -13h16z', '#39D353', 'data-r="set"') +
        live('speed', LX, 174, 54, MID + ' font-weight="500"') + label(LX, 194, 13, 'km/h', MID) + SIGN(LX, 219, 16) +
        live('gear', RX, 178, 50, MID + ' font-weight="500"') + '<g data-r="auto"><rect x="' + (RX - 11) + '" y="190" width="22" height="22" rx="3" fill="none" stroke="#C8D2D8" stroke-width="1.5"/>' + label(RX, 207, 17, 'A', MID) + '</g>' +
        tank('fuel', LX, '#E8F0F4') + icon(PUMP, LX - 9, Y + 100, 18, '#E8F0F4') + tank('adblue', RX, '#4AA8FF') + label(RX, Y + 114, 12, 'AdBlue', MID + ' fill="#7CC0FF"') +
        live('clock', 350, 30, 17) + live('watertext', 494, 30, 17, END) +
        '<g data-r="ccbox">' + live('cruise', 422, 92, 30, MID + ' fill="#39D353" ' + BOLD) + label(422, 110, 12, 'km/h', MID + ' fill="#39D353"') + '</g>' +
        live('use', 422, 318, 14, MID) + live('odo', 422, 337, 13, MID + ' ' + DIM) + live('range', 350, 60, 13, 'fill="#BFD0DA"') + live('bar', 494, 60, 13, END + ' fill="#BFD0DA"'),
      draw: (p, v) => {
        common(p, v);
        p.turn('speedneedle', speed(v.needle), LX, Y); p.turn('rpmneedle', rpm(v.rpm / 100), RX, Y);
        ['cc', 'set', 'ccbox'].forEach((name) => p.show(name, v.cruise > 0));
        p.fill('ccarc', v.cruise / 120); p.text('cruise', v.cruise);
        p.set('set', 'transform', 'translate(' + at(LX, Y, R - 6, speed(v.cruise)) + ') rotate(' + speed(v.cruise) + ')');
        p.show('auto', v.auto); p.fill('fuel', v.fuel); p.fill('adblue', v.adblue);
        p.text('clock', v.clock); p.text('watertext', v.water + ' °C'); p.text('range', v.range + ' km'); p.text('bar', v.bar.toFixed(1) + ' bar');
        p.text('use', 'Ø ' + v.use + ' l/100km'); p.text('odo', v.odo + ' km');
      }
    };
  })();

  // ------------------------------------------------------------------ Renault
  // A landscape at dusk, the speed on a plate at the top, the engine on a line.
  // On the electric one that line goes from charging to full power.
  const renaultWith = (electric) => {
    const rpmX = (r) => 262 + clamp(r, 0, 2500) * 0.128;
    const powerX = (part) => 422 + clamp(part, -1, 1) * 160;
    const box = (x, y, w, h) => '<rect x="' + x + '" y="' + y + '" width="' + w + '" height="' + h + '" rx="3" fill="#0B0F16" opacity=".85"/>';
    const row = (i, shape, title, name) => box(36, 92 + i * 52, 172, 46) + icon(shape, 46, 106 + i * 52, 19, '#D5DBE2') + label(76, 111 + i * 52, 12, title, DIM) + live(name, 76, 130 + i * 52, electric ? 14 : 17, BOLD);
    return {
      svg: '<defs>' + gradient('re-sky', [[0, '#04060C'], [0.8, '#1B2438'], [1, '#4A2230']], DOWN) + gradient('re-plate', [[0, '#1B1E24'], [1, '#6B7077']], DOWN) + gradient('re-bar', [[0, '#101A8A'], [1, '#3448FF']], 'gradientUnits="userSpaceOnUse" x1="262" y1="0" x2="582" y2="0"') + '</defs>' +
        '<rect width="844" height="168" fill="url(#re-sky)"/>' +
        area('M0 148L70 128 150 142 230 120 320 150 422 166 520 150 610 124 700 140 770 122 844 140V344H0z', '#06080C') +
        path('M0 148L70 128 150 142 230 120 320 150 422 166 520 150 610 124 700 140 770 122 844 140', '#C2323C', 1.5, 'opacity=".7"') +
        area('M322 0H522L486 78H358z', 'url(#re-plate)') + path('M322 0L358 78M522 0L486 78', '#fff', 4) +
        live('speed', 422, 54, 56, MID + ' font-weight="700"') + label(422, 71, 12, 'km/h', MID) + SIGN(560, 38, 21) +
        '<g data-r="cc">' + live('cruise', 292, 46, 24, MID + ' fill="#28D7E5" ' + BOLD) + label(292, 60, 11, 'SET', MID + ' fill="#28D7E5"') + '</g>' +
        path('M392 172L322 240M452 172L522 240', '#E9EDF2', 4) + path('M422 176v10M422 196v18', '#7A828C', 2) +
        live('clock', 36, 36, 18, BOLD) + live('watertext', 36, 60, 15) +
        row(0, DROP, 'Average', 'use') + row(1, CLOCK, 'Odometer', 'odo') + row(2, PUMP, 'Range', 'range') +
        box(640, 92, 168, 98) + icon(BRAKE, 652, 102, 19, '#D5DBE2') + live('bar', 796, 118, 16, END + ' ' + BOLD) +
        [1, 2].map((n) => label(654, 126 + n * 24, 13, n) + path('M672 ' + (122 + n * 24) + 'h124', '#2A313B', 7) + meter('air' + n, 'M672 ' + (122 + n * 24) + 'h124', '#F2F5F8', 7) + path('M700 ' + (117 + n * 24) + 'v10', '#E0322B', 2)).join('') +
        '<path d="M258 272V262H586V272M258 294V304H586V294" fill="none" stroke="#C9D0D8" stroke-width="1.5"/>' +
        (electric
          ? area('', '#2638F0', 'data-r="power"') + path('M422 262v10M422 294v10', '#C9D0D8', 1.5) + label(262, 320, 12, 'CHARGE') + label(582, 320, 12, 'POWER', END)
          : meter('rpm', 'M' + rpmX(0) + ' 283H' + rpmX(2500), 'url(#re-bar)', 20) + path('M' + rpmX(900) + ' 299H' + rpmX(1400), '#35C76B', 4) + path('M' + rpmX(2100) + ' 299H' + rpmX(2500), '#E0322B', 4) +
            list(0, 25, 5).map((r) => label(rpmX(r * 100), 320, 13, r, MID)).join('')) +
        path('M0 270v26', '#fff', 5, 'data-r="tip"') +
        live('mode', 412, 255, 24, END + ' ' + BOLD) + live('gear', 420, 255, 28, BOLD) +
        path('M0 332H226L240 324M844 332H618L604 324', '#C2323C', 2) +
        icon(electric ? BATTERY : PUMP, 212, 262, 22, '#28D7E5') + live('fuel', 223, 304, 16, MID + ' fill="#28D7E5" ' + BOLD) + icon(electric ? PUMP : DROP, 612, 262, 22, '#28D7E5') + live('adblue', electric ? 634 : 623, 304, 16, MID + ' fill="#28D7E5" ' + BOLD),
      draw: (p, v) => {
        common(p, v);
        const tip = electric ? powerX(v.power) : rpmX(v.rpm);
        p.set('tip', 'transform', 'translate(' + tip.toFixed(1) + ' 0)');
        if (electric) p.set('power', 'd', 'M422 273H' + tip.toFixed(1) + 'v20H422z');
        else p.fill('rpm', v.rpm / 2500);
        p.show('cc', v.cruise > 0); p.text('cruise', v.cruise); p.text('mode', v.auto ? 'A' : '');
        p.text('clock', v.clock); p.text('watertext', v.water + ' °C');
        p.text('use', v.use + (electric ? ' kWh/100km' : ' l/100km')); p.text('odo', v.odo + ' km'); p.text('range', v.range + ' km'); p.text('bar', v.bar.toFixed(1) + ' bar');
        p.fill('air1', v.bar / 12); p.fill('air2', v.bar / 12);
        p.text('fuel', Math.round(100 * v.fuel) + '%'); p.text('adblue', electric ? v.range + ' km' : Math.round(100 * v.adblue) + '%');
      }
    };
  };
  const renault = renaultWith(false), renaultElectric = renaultWith(true);

  // ---------------------------------------------------------- Scania electric
  // Two round scales with red needles; the right one goes from charging to power.
  const scaniaElectric = (function () {
    const LX = 170, RX = 674, Y = 172, R = 140;
    const speed = (s) => s < 20 ? -126 + s * 1.05 : -105 + (Math.min(s, 130) - 20) * 2.1;
    const power = (part) => clamp(part, -1, 1) * (part < 0 ? 70 : 122);
    const tick = (x, deg, long, color, width) => path('M' + at(x, Y, R, deg) + 'L' + at(x, Y, R - long, deg), color, width);
    const ring = (x) => path(arc(x, Y, R + 15, -128, 128), 'url(#se-ring)', 5) + '<circle cx="' + x + '" cy="' + Y + '" r="' + (R + 12) + '" fill="url(#se-face)"/>';
    const needle = (name, x) => path('M' + (x - 4) + ' ' + (Y - R + 4) + 'L' + (x - 2) + ' ' + (Y - R + 38) + 'h4L' + (x + 4) + ' ' + (Y - R + 4) + 'z', '#FF2020', 3, 'data-r="' + name + '"');
    const tab = (x) => '<rect x="' + x + '" y="136" width="42" height="74" rx="4" fill="#0D2B3C"/>';
    const row = (y, shape, name) => icon(shape, 368, y - 16, 20, '#E6EEF0') + live(name, 474, y, 18, END + ' fill="#4CE05A" ' + BOLD);
    return {
      svg: '<defs>' + gradient('se-ring', [[0, '#8FA3C4'], [0.5, '#4A5566'], [1, '#1A1F27']], DOWN) + '<radialGradient id="se-face"><stop offset=".6" stop-color="#000"/><stop offset="1" stop-color="#0A0D10"/></radialGradient></defs>' +
        ring(LX) + ring(RX) +
        path(arc(LX, Y, R, -126, 126), '#EDF3F5', 2.5) + list(0, 130, 5).map((s) => tick(LX, speed(s), s % 20 && s % 130 ? s % 10 ? 5 : 8 : 14, '#EDF3F5', s % 20 ? 1.5 : 2.5)).join('') +
        list(20, 120, 20).map((s) => { const c = at(LX, Y, R - 33, speed(s)); return label(c[0], Number(c[1]) + 7, 20, s, MID); }).join('') + label(LX, 76, 11, 'km/h', MID + ' ' + DIM) +
        path(arc(RX, Y, R, -126, 126), '#7F98A8', 1.5) + list(-70, -2, 2).map((d) => tick(RX, d, 7, '#7FB4E8', 1.5)).join('') + list(2, 122, 2).map((d) => tick(RX, d, 7, d > 104 ? '#D9605A' : '#8FD9A8', 1.5)).join('') +
        tick(RX, 0, 22, '#EDF3F5', 2.5) + tick(RX, -105, 10, '#EDF3F5', 1.5) + tick(RX, -126, 14, '#EDF3F5', 2.5) + tick(RX, 126, 14, '#EDF3F5', 2.5) +
        path(arc(RX, Y, R - 22, -2, -62), '#AFC4D2', 1.5) + label(RX - 74, 124, 10, 'CHARGE', 'fill="#AFC4D2" transform="rotate(-48 ' + (RX - 74) + ' 124)" ' + MID) + label(RX + 74, 124, 10, 'POWER', 'fill="#AFC4D2" transform="rotate(48 ' + (RX + 74) + ' 124)" ' + MID) +
        needle('speedneedle', LX) + needle('powerneedle', RX) +
        live('speed', LX, 178, 54, MID + ' font-weight="500"') + label(LX, 197, 12, 'km/h', MID + ' ' + DIM) + live('odo', LX, 228, 15, MID) + live('use', LX, 250, 13, MID + ' ' + DIM) +
        live('clock', RX, 176, 34, MID) + live('watertext', RX, 202, 18, MID) + live('bar', RX, 228, 14, MID + ' ' + DIM) +
        path('M336 34H508', '#8E9BA3', 2) + SIGN(422, 66, 19) + label(422, 118, 15, 'Electric drive', MID + ' ' + BOLD) + path('M356 128H488', '#5B6B74', 1) +
        row(164, BATTERY, 'battery') + row(200, PUMP, 'range') +
        tab(322) + icon(BATTERY, 330, 162, 20, '#E6EEF0') + path('M358 206V140', '#1F3A28', 4) + meter('fuel', 'M358 206V140', '#4CE05A', 4) +
        tab(480) + live('gear', 501, 168, 22, MID + ' ' + BOLD) + live('mode', 501, 197, 20, MID + ' ' + BOLD) +
        '<g data-r="cc">' + label(422, 254, 12, 'SET', MID + ' fill="#4CE05A"') + live('cruise', 422, 280, 26, MID + ' fill="#4CE05A" ' + BOLD) + '</g>' +
        path('M96 326l8 -8H236l8 8M600 326l8 -8H740l8 8', '#8E9BA3', 1.5),
      draw: (p, v) => {
        common(p, v);
        p.turn('speedneedle', speed(v.needle), LX, Y); p.turn('powerneedle', power(v.power), RX, Y);
        p.text('battery', Math.round(100 * v.fuel) + ' %'); p.text('range', v.range + ' km'); p.fill('fuel', v.fuel);
        p.text('mode', v.auto ? 'A' : 'M'); p.show('cc', v.cruise > 0); p.text('cruise', v.cruise);
        p.text('odo', v.odo + ' km'); p.text('use', v.use + ' kWh/100km'); p.text('clock', v.clock);
        p.text('watertext', v.water + ' °C'); p.text('bar', v.bar.toFixed(1) + ' bar');
      }
    };
  })();

  // ------------------------------------------------------------- DAF electric
  // Two scales with cut corners, each with a white needle and a blue band.
  const dafElectric = (function () {
    // Corners and numbers of the left scale: value, x, y. The right one is a mirror image.
    const SPEED = [[0, 125, 292], [20, 64, 244], [40, 28, 149], [53, 28, 84], [60, 58, 54], [68, 97, 32], [80, 144, 27], [100, 202, 21], [120, 262, 21]];
    const POWER = [[-75, 125, 292], [-25, 64, 244], [0, 34, 164], [22, 28, 84], [37, 58, 54], [50, 97, 32], [75, 176, 24], [100, 262, 21]].map((c) => [c[0], 844 - c[1], c[2]]);
    /** The point of a value, and the corners of the scale before it. */
    const find = (scale, value) => {
      const i = Math.max(1, scale.findIndex((c) => c[0] >= value)), a = scale[i - 1], b = scale[i], part = (value - a[0]) / (b[0] - a[0]);
      return { x: a[1] + (b[1] - a[1]) * part, y: a[2] + (b[2] - a[2]) * part };
    };
    // Towards the middle of the dial.
    const inside = (point, right, part) => ({ x: point.x + ((right ? 674 : 170) - point.x) * part, y: point.y + (160 - point.y) * part });
    const show = (point) => point.x.toFixed(1) + ' ' + point.y.toFixed(1);
    const band = (scale, right, from, to) => 'M' + [from].concat(scale.map((c) => c[0]).filter((v) => v > from && v < to), to).map((v) => show(inside(find(scale, v), right, 0.06))).join('L');
    const ticks = (scale, right, values) => values.map((v) => { const c = find(scale, v); return path('M' + show(c) + 'L' + show(inside(c, right, 0.1)), '#DCE6EE', 2); }).join('');
    const names = (scale, right, values) => values.map((v) => { const c = inside(find(scale, v), right, 0.3); return wide(c.x, c.y + 6, 15, v, 'middle'); }).join('');
    const outline = (scale) => 'M' + scale.map((c) => c[1] + ' ' + c[2]).join('L');
    const needle = (name) => path('', '#fff', 3, 'data-r="' + name + '" stroke-linecap="round"');
    const air = (n) => '<circle cx="606" cy="' + (214 + n * 24) + '" r="8" fill="none" stroke="#B9C6D0" stroke-width="1.2"/>' + label(606, 218 + n * 24, 10, n, MID) + path('M624 ' + (214 + n * 24) + 'h84', '#12243A', 8) + meter('air' + n, 'M624 ' + (214 + n * 24) + 'h84', '#2E95FF', 8);
    return {
      svg: path(outline(SPEED) + 'M125 292L286 306L310 276', '#DCE6EE', 2) + path(outline(POWER) + 'M719 292L558 306L534 276', '#DCE6EE', 2) +
        path('', '#1F5FE0', 12, 'data-r="speedband" stroke-linejoin="round"') + path('', '#1F5FE0', 12, 'data-r="powerband" stroke-linejoin="round"') +
        ticks(SPEED, false, list(0, 120, 20)) + ticks(POWER, true, list(-75, 100, 25)) + names(SPEED, false, list(0, 120, 20)) + names(POWER, true, list(0, 100, 25)) +
        needle('speedneedle') + needle('powerneedle') + wide(196, 320, 10, 'KM/H', 'middle', DIM) + wide(648, 320, 10, 'POWER %', 'middle', DIM) +
        wide(200, 182, 50, '', 'middle', 'data-r="speed"') + SIGN(218, 112, 17) + '<g data-r="cc">' + wide(206, 224, 17, '', 'middle', 'data-r="cruise" fill="#4AE08A"') + '</g>' +
        icon(PUMP, 556, 140, 20, '#DCE6EE') + wide(656, 158, 24, '', 'middle', 'data-r="range"') + icon(BATTERY, 580, 176, 20, '#DCE6EE') + wide(656, 193, 19, '', 'middle', 'data-r="battery"') + air(1) + air(2) +
        wide(422, 40, 19, '', 'middle', 'data-r="clock"') + path('M388 110L346 232M456 110L498 232', '#C2502A', 3) +
        path('M402 148q20 -9 40 0l5 22v52h-50v-52z', '#8E9BA3', 1.5) + path('M400 226h12M432 226h12', '#FF3030', 4) +
        wide(422, 280, 26, '', 'middle', 'data-r="gear"') + wide(422, 300, 11, '', 'middle', DIM + ' data-r="mode"') +
        wide(90, 338, 12, '', 'middle', 'data-r="odo"') + wide(300, 338, 12, '', 'middle', 'data-r="watertext"') + wide(730, 338, 12, '', 'middle', 'data-r="use"'),
      draw: (p, v) => {
        common(p, v);
        const speed = clamp(v.needle, 0, 120), power = clamp(v.power, -1, 1) * (v.power < 0 ? 75 : 100);
        [['speed', SPEED, false, speed], ['power', POWER, true, power]].forEach((s) => {
          const c = find(s[1], s[3]);
          p.set(s[0] + 'needle', 'd', 'M' + show(inside(c, s[2], 0.08)) + 'L' + show(inside(c, s[2], 0.42)));
          p.set(s[0] + 'band', 'd', band(s[1], s[2], Math.min(0, s[3]), Math.max(0, s[3])));
        });
        p.show('cc', v.cruise > 0); p.text('cruise', 'SET ' + v.cruise);
        p.text('range', v.range + ' km'); p.text('battery', Math.round(100 * v.fuel) + ' %'); p.fill('air1', v.bar / 12); p.fill('air2', v.bar / 12);
        p.text('mode', v.auto ? 'AUTO' : 'MANUAL'); p.text('clock', v.clock); p.text('odo', v.odo + ' KM'); p.text('watertext', v.water + ' °C'); p.text('use', v.use + ' KWH/100KM');
      }
    };
  })();

  // -------------------------------------------------------------------- Iveco
  // Two rings joined by one line around a blue horizon; the rings fill up.
  const iveco = (function () {
    const LX = 176, RX = 668, Y = 170, R = 128;
    const speed = (s) => -151 + clamp(s, 0, 120) * 1.63, rpm = (r) => 132 - clamp(r, 0, 30) * 5.23;
    const ticks = (x, angle, values, major) => values.map((v) => path('M' + at(x, Y, R - 3, angle(v)) + 'L' + at(x, Y, R - (v % major ? 8 : 13), angle(v)), '#E6EEF5', v % major ? 1.2 : 2.2)).join('');
    const names = (x, angle, values) => values.map((v) => { const c = at(x, Y, R - 29, angle(v)); return label(c[0], Number(c[1]) + 6, 17, v, MID + ' ' + BOLD); }).join('');
    const small = (name, x, color, r, from, to) => path(arc(x, Y, r, from, to), '#26394A', 5) + meter(name, arc(x, Y, r, from, to), color, 5);
    const line = (name, x, y, w) => path('M' + x + ' ' + y + 'h' + w, '#26394A', 5) + meter(name, 'M' + x + ' ' + y + 'h' + w, '#E6EEF5', 5);
    return {
      svg: '<defs><clipPath id="iv-clip"><path d="M238 44C330 60 514 60 606 44V283C554 262 524 280 480 280H364C320 280 290 262 238 283z"/></clipPath>' + glow('iv-sun', '#BFE6FF') + gradient('iv-sky', [[0, '#04101E'], [1, '#2F7DB8']], DOWN) + gradient('iv-land', [[0, '#1D5C8E'], [1, '#03101C']], DOWN) + gradient('iv-side', [[0, '#000'], [0.25, '#000', 0], [0.75, '#000', 0], [1, '#000']]) + '<radialGradient id="iv-in"><stop offset=".55" stop-color="#02060B"/><stop offset="1" stop-color="#02060B" stop-opacity="0"/></radialGradient></defs>' +
        '<g clip-path="url(#iv-clip)"><rect width="844" height="168" fill="url(#iv-sky)"/><rect y="168" width="844" height="140" fill="url(#iv-land)"/><ellipse cx="422" cy="168" rx="210" ry="26" fill="url(#iv-sun)"/>' +
        path('M410 170L300 300M434 170L544 300', '#C9E6FA', 2, 'opacity=".7"') + path('M417 172L376 282M427 172L468 282', '#fff', 4, 'stroke-dasharray="26 20"') + '<rect x="238" width="368" height="344" fill="url(#iv-side)"/></g>' +
        '<circle cx="' + LX + '" cy="' + Y + '" r="' + (R + 30) + '" fill="url(#iv-in)"/><circle cx="' + RX + '" cy="' + Y + '" r="' + (R + 30) + '" fill="url(#iv-in)"/>' +
        path('M300 66C380 78 464 78 544 66', '#39C5F2', 3) + path('M238 283C290 262 320 280 364 280H480C524 280 554 262 606 283', '#DCE8F2', 2.5) + path('M372 280h100', '#39C5F2', 3) +
        path(arc(LX, Y, R, -210, 44), '#EDF4FA', 3.5) + path(arc(RX, Y, R, 210, -25), '#EDF4FA', 3.5) +
        path(arc(RX, Y, R - 1, rpm(25), rpm(30)), '#FF3B4B', 6) + path(arc(RX, Y, R - 1, rpm(9), rpm(14)), '#3FD46B', 6) +
        meter('speedring', arc(LX, Y, R - 8, speed(0), speed(120)), '#22C3F3', 12) + meter('rpmring', arc(RX, Y, R - 8, rpm(0), rpm(30)), '#22C3F3', 12) +
        ticks(LX, speed, list(0, 120, 5), 10) + ticks(RX, rpm, list(0, 30, 1), 5) + names(LX, speed, list(10, 110, 20)) + names(RX, rpm, list(0, 30, 5)) +
        live('speed', LX, 188, 58, MID + ' ' + BOLD) + label(LX, 208, 13, 'km/h', MID + ' ' + DIM) +
        live('gear', RX, 190, 58, MID + ' ' + BOLD) + live('mode', RX, 210, 14, MID + ' ' + DIM) +
        small('fuel', LX, '#E6EEF5', 98, 206, 154) + icon(PUMP, LX - 8, Y + 64, 17, '#E6EEF5') + small('adblue', RX, '#22C3F3', 98, 206, 154) + label(RX, Y + 78, 12, 'AdBlue', MID + ' fill="#22C3F3"') +
        icon(HEAT, 60, 12, 17, '#E6EEF5') + line('water', 84, 20, 90) + live('watertext', 182, 25, 14) + icon(BRAKE, 640, 12, 17, '#E6EEF5') + line('air', 664, 20, 90) + live('bar', 762, 25, 14) +
        SIGN(330, 112, 19) + '<g data-r="cc">' + live('cruise', 514, 116, 26, MID + ' fill="#4AE08A" ' + BOLD) + label(514, 131, 11, 'SET', MID + ' fill="#4AE08A"') + '</g>' +
        live('clock', 422, 58, 17, MID) + live('odo', 422, 304, 15, MID) + live('use', 60, 332, 14) + live('range', 784, 332, 14, END),
      draw: (p, v) => {
        common(p, v);
        p.fill('speedring', v.needle / 120); p.fill('rpmring', v.rpm / 3000);
        p.text('mode', v.auto ? 'AUTO' : 'MANUAL'); p.fill('fuel', v.fuel); p.fill('adblue', v.adblue);
        p.fill('water', v.water / 120); p.text('watertext', v.water + ' °C'); p.fill('air', v.bar / 12); p.text('bar', v.bar.toFixed(1) + ' bar');
        p.show('cc', v.cruise > 0); p.text('cruise', v.cruise);
        p.text('clock', v.clock); p.text('odo', v.odo + ' km'); p.text('use', 'Ø ' + v.use + ' l/100km'); p.text('range', v.range + ' km');
      }
    };
  })();

  const BRANDS = { scania, volvo, daf, man, mercedes, renault, iveco };
  // Series with a cluster of their own; the others have that of their brand.
  const SERIES = { 'scania.s_2024e': scaniaElectric, 'daf.xf_electric': dafElectric, 'renault.etech_t': renaultElectric };

  /** Draws the cluster of a truck into `svg`; returns what moves it, or null. */
  window.createCluster = (brand, model, svg) => {
    const pick = (from, key) => Object.prototype.hasOwnProperty.call(from, key) ? from[key] : null;
    const cluster = pick(SERIES, model) || pick(BRANDS, brand);
    svg.innerHTML = cluster ? cluster.svg : '';
    if (!cluster) return null;
    const p = parts(svg);
    if (cluster.ready) cluster.ready(p, svg);
    return (values) => cluster.draw(p, values);
  };
})();
