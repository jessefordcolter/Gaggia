// web_ui.h — self-contained dashboard HTML/JS/CSS served from ESP32 PROGMEM
// No external dependencies: chart is drawn on <canvas> with pure JS.
// WebSocket auto-connects to the serving host (works in AP and STA mode).

#pragma once
#include <pgmspace.h>

static const char INDEX_HTML[] PROGMEM = R"rawhtml(
<!DOCTYPE html>
<html lang="en">
<head>
<meta charset="UTF-8">
<meta name="viewport" content="width=device-width,initial-scale=1">
<title>Gaggia Pressure Test Rig</title>
<style>
*{box-sizing:border-box;margin:0;padding:0}
html,body{height:100%;overflow:hidden}
body{background:#080808;color:#d0d0d0;font-family:'Courier New',monospace;font-size:13px}

/* ── Header ── */
.hdr{display:flex;align-items:center;justify-content:space-between;
     padding:10px 16px;border-bottom:1px solid #222;background:#0f0f0f;height:44px}
.hdr-title{font-size:13px;letter-spacing:3px;color:#c0c0c0}
.hdr-right{display:flex;align-items:center;gap:16px;font-size:11px;color:#444}
.dot{width:8px;height:8px;border-radius:50%;background:#333;display:inline-block;margin-right:6px;transition:background .3s}
.dot.on{background:#00dd55;box-shadow:0 0 7px #00dd55}
#connLabel{color:#555}

/* ── Main grid ── */
.grid{display:grid;grid-template-columns:1fr 290px;
      grid-template-rows:1fr 170px;gap:10px;padding:10px;
      height:calc(100vh - 44px)}

/* ── Panels ── */
.panel{background:#0f0f0f;border:1px solid #1e1e1e;border-radius:3px;padding:10px;overflow:hidden}
.ptitle{font-size:10px;letter-spacing:2px;color:#444;text-transform:uppercase;margin-bottom:8px}

/* ── Chart ── */
#chartCanvas{display:block;width:100%;height:calc(100% - 22px)}

/* ── Right panel ── */
.rpanel{display:flex;flex-direction:column;gap:8px;overflow-y:auto;padding-right:2px}

/* ── Stat cards ── */
.cards{display:grid;grid-template-columns:1fr 1fr;gap:6px}
.card{background:#0a0a0a;border:1px solid #1e1e1e;border-radius:3px;padding:8px}
.clabel{font-size:9px;letter-spacing:1px;color:#444;text-transform:uppercase}
.cval{font-size:20px;line-height:1.2;transition:color .2s}
.csub{font-size:10px;color:#333;margin-top:1px}
.blue .cval{color:#2288ff}
.red  .cval{color:#dd4411}
.amber.cval,.amber .cval{color:#ddaa00}
.green.cval,.green .cval{color:#00cc44}

/* ── Weight card ── */
.weight-card{background:#0a0a0a;border:1px solid #1e1e1e;border-radius:3px;padding:10px}
.weight-val{font-size:34px;color:#00cc88;line-height:1.1;margin-top:2px;
            transition:color .2s;font-weight:bold}
.weight-val.uncal{color:#333}

/* ── OPV card ── */
.opv-card{background:#0a0a0a;border:1px solid #1e1e1e;border-radius:3px;
          padding:8px;display:flex;justify-content:space-between;align-items:center}
.opv-label{font-size:9px;letter-spacing:1px;color:#444;text-transform:uppercase}
#opvVal{font-size:15px;color:#00cc44;transition:color .2s}
#opvVal.cracked{color:#ffaa00;animation:pulse 0.8s infinite alternate}
@keyframes pulse{from{opacity:.7}to{opacity:1}}

/* ── Controls ── */
.ctrl-panel{background:#0a0a0a;border:1px solid #1e1e1e;border-radius:3px;padding:10px}
.ctrl-row{margin-bottom:10px}
.ctrl-lbl{display:flex;justify-content:space-between;
          font-size:10px;color:#444;text-transform:uppercase;letter-spacing:1px;margin-bottom:5px}
#speedReadout{color:#d0d0d0}
input[type=range]{width:100%;-webkit-appearance:none;height:3px;background:#222;border-radius:2px;outline:none}
input[type=range]::-webkit-slider-thumb{-webkit-appearance:none;width:14px;height:14px;
  border-radius:50%;background:#dd4411;cursor:pointer;box-shadow:0 0 4px #dd4411}
.btn-row{display:flex;gap:6px}
.btn{flex:1;padding:7px 4px;border:1px solid #2a2a2a;background:#151515;
     color:#888;border-radius:3px;cursor:pointer;font:11px 'Courier New',monospace;
     letter-spacing:1px;transition:background .1s,color .1s}
.btn:hover{background:#1e1e1e;color:#ccc}
.btn:disabled{opacity:.3;cursor:default;pointer-events:none}
.btn.stop{border-color:#aa2200;color:#ff4422;background:#1a0800}
.btn.stop:hover{background:#280a00}
.btn.tare{border-color:#006644;color:#00cc88;background:#001a11}
.btn.tare:hover{background:#002a1a}
.btn.cal{border-color:#224488;color:#4488dd;background:#0a1420}
.btn.cal:hover{background:#0e1e30}
.btn.armed{border-color:#886600;color:#ffcc00;background:#1a1400;animation:armpulse 1s ease-in-out infinite}
@keyframes armpulse{0%,100%{box-shadow:none}50%{box-shadow:0 0 8px #886600}}

/* ── Scale calibration panel ── */
.scale-panel{background:#0a0a0a;border:1px solid #1e1e1e;border-radius:3px;padding:10px}
.cal-status{font-size:10px;padding:4px 6px;background:#111;border:1px solid #1a1a1a;
            border-radius:2px;color:#444;margin:6px 0;min-height:24px;letter-spacing:.5px}
.cal-status.ok{color:#00cc44;border-color:#003322}
.cal-status.warn{color:#ddaa00;border-color:#332200}
.cal-pts-wrap{display:flex;flex-wrap:wrap;gap:4px;min-height:18px;margin-bottom:6px}
.cal-tag{font-size:10px;background:#151515;border:1px solid #222;border-radius:2px;
         padding:1px 7px;color:#888}
.cal-input-row{display:flex;gap:6px;margin-bottom:6px}
.cal-input-row input{flex:1;background:#0d0d0d;border:1px solid #252525;color:#d0d0d0;
  padding:5px 8px;border-radius:3px;font:11px 'Courier New',monospace;outline:none;
  -webkit-appearance:none}
.cal-input-row input:focus{border-color:#336699}
.cal-input-row input::placeholder{color:#2a2a2a}

/* ── Pressure calibration panel ── */
.pcal-step{margin-bottom:10px;padding-bottom:10px;border-bottom:1px solid #141414}
.pcal-step:last-child{border-bottom:none;margin-bottom:0;padding-bottom:0}
.pcal-step-label{font-size:9px;letter-spacing:1px;color:#444;text-transform:uppercase;
                 margin-bottom:4px;display:flex;align-items:center;gap:8px}
.pcal-ok-badge{color:#00cc44;font-size:11px}
.pcal-peak-disp{font-size:11px;min-height:16px;margin:4px 0;padding:3px 6px;
                background:#111;border-radius:2px;color:#555;letter-spacing:.3px}
.pcal-peak-disp.armed{color:#ddaa00}
.pcal-peak-disp.ready{color:#00cc44}
.pcal-result-ta{width:100%;background:#030d08;border:1px solid #003322;color:#00cc88;
                font:10px 'Courier New',monospace;padding:7px;border-radius:3px;
                resize:none;outline:none;margin-top:6px;line-height:1.6;
                white-space:pre}

/* ── Log panel ── */
.log-panel{grid-column:1/-1}
.log-hdr{display:flex;align-items:center;gap:6px;margin-bottom:6px}
.log-hdr .ptitle{margin:0;flex:1}
.smBtn{padding:3px 9px;border:1px solid #2a2a2a;background:#151515;color:#666;
       border-radius:3px;cursor:pointer;font:10px 'Courier New',monospace;letter-spacing:1px}
.smBtn:hover{background:#222;color:#aaa}
.tbl-wrap{overflow-y:auto;height:calc(100% - 32px)}
table{width:100%;border-collapse:collapse;font-size:10px}
th{color:#333;text-align:left;padding:2px 8px;border-bottom:1px solid #191919;position:sticky;top:0;background:#0f0f0f}
td{color:#555;padding:2px 8px;white-space:nowrap}
tr.opv-row td{color:#ddaa00 !important}
tr.mark-row td{color:#2288ff !important}
</style>
</head>
<body>

<!-- ── Header ── -->
<div class="hdr">
  <span class="hdr-title">GAGGIA PRESSURE TEST RIG</span>
  <div class="hdr-right">
    <span><span class="dot" id="dot"></span><span id="connLabel">DISCONNECTED</span></span>
    <span id="wsAddr" style="color:#2a2a2a">ws://192.168.4.1/ws</span>
  </div>
</div>

<!-- ── Main grid ── -->
<div class="grid">

  <!-- Chart -->
  <div class="panel" id="chartPanel">
    <div class="ptitle" id="chartTitle">LIVE PRESSURE &nbsp;— last 60 s &nbsp;
      <span style="color:#2288ff">&#9644; MEASURED</span> &nbsp;
      <span style="color:#dd4411">&#9644; PUMP CAPACITY EST.</span>
    </div>
    <canvas id="chartCanvas"></canvas>
  </div>

  <!-- Right column -->
  <div class="rpanel">

    <!-- Pressure / pump stats -->
    <div class="cards">
      <div class="card blue">
        <div class="clabel">Measured</div>
        <div class="cval" id="measBar">--</div>
        <div class="csub" id="measPsi">-- psi</div>
      </div>
      <div class="card red">
        <div class="clabel">Pump Est.</div>
        <div class="cval" id="pumpBar">--</div>
        <div class="csub">bar</div>
      </div>
      <div class="card">
        <div class="clabel">RPM</div>
        <div class="cval" id="rpmVal">--</div>
        <div class="csub">tacho</div>
      </div>
      <div class="card amber">
        <div class="clabel">Peak</div>
        <div class="cval" id="peakVal">--</div>
        <div class="csub">bar</div>
      </div>
    </div>

    <!-- Weight display -->
    <div class="weight-card">
      <div class="clabel">Weight (combined)</div>
      <div class="weight-val uncal" id="weightVal">-- g</div>
      <div class="csub" id="weightSub">tare &amp; calibrate below</div>
    </div>

    <!-- OPV -->
    <div class="opv-card">
      <span class="opv-label">OPV Status</span>
      <span id="opvVal">WAITING</span>
    </div>

    <!-- Pump controls -->
    <div class="ctrl-panel">
      <div class="ctrl-row">
        <div class="ctrl-lbl">Pump Speed <span id="speedReadout">0 %  —  0 RPM</span></div>
        <input type="range" id="speedSlider" min="0" max="100" value="0">
      </div>
      <div class="btn-row">
        <button class="btn stop" id="stopBtn">&#9632; STOP</button>
        <button class="btn" id="resetBtn">RESET PEAK</button>
      </div>
    </div>

    <!-- Scale calibration panel -->
    <div class="scale-panel">
      <div class="ptitle">SCALE CALIBRATION</div>
      <div class="btn-row" style="margin-bottom:8px">
        <button class="btn tare" id="tareBtn">&#9651; TARE / ZERO</button>
      </div>
      <div class="cal-status" id="calStatus">Tare first, then add weights below</div>
      <div class="cal-pts-wrap" id="calPtList"></div>
      <div class="cal-input-row">
        <input type="number" id="calWeight" placeholder="grams (e.g. 100)"
               min="0.1" max="5000" step="0.1">
        <button class="btn cal" id="addCalBtn">ADD</button>
      </div>
      <div class="btn-row">
        <button class="btn cal" id="calComputeBtn">COMPUTE CAL</button>
        <button class="btn" id="calClearBtn">CLEAR</button>
      </div>
    </div>

    <!-- ════════════════════════════════════════════════════════
         PRESSURE SENSOR CALIBRATION
         3-step: capture zero → arm spike → add points → compute
         ════════════════════════════════════════════════════════ -->
    <div class="scale-panel">
      <div class="ptitle">PRESSURE SENSOR CAL</div>

      <!-- ① Zero capture -->
      <div class="pcal-step">
        <div class="pcal-step-label">
          ① ZERO &nbsp;<span class="pcal-ok-badge" id="pcalZeroOk" style="display:none">✓</span>
        </div>
        <div class="cal-status" id="pcalZeroStatus">Capture at atmosphere (0 bar)</div>
        <div class="btn-row" style="margin-top:4px">
          <button class="btn" id="pcalZeroBtn">CAPTURE ZERO</button>
        </div>
      </div>

      <!-- ② Spike capture -->
      <div class="pcal-step">
        <div class="pcal-step-label">② SPIKE CAPTURE</div>
        <div class="cal-status" id="pcalArmStatus">ARM → pump up → GRAB when peaked</div>
        <div class="pcal-peak-disp" id="pcalPeakDisp">—</div>
        <div class="btn-row" style="margin-top:4px">
          <button class="btn" id="pcalArmBtn">ARM SPIKE</button>
          <button class="btn" id="pcalGrabBtn" disabled>GRAB PEAK</button>
        </div>
      </div>

      <!-- ③ Add point -->
      <div class="pcal-step">
        <div class="pcal-step-label">
          ③ ADD POINT &nbsp;<span id="pcalPtCount" style="color:#555;font-size:9px">0/6</span>
        </div>
        <div class="cal-status" id="pcalAddStatus">Enter pump gauge value → ADD</div>
        <div class="cal-pts-wrap" id="pcalPtList"></div>
        <div class="cal-input-row">
          <input type="number" id="pcalBarInput" placeholder="bar (e.g. 8.0)"
                 min="0" max="15" step="0.1">
          <button class="btn cal" id="pcalAddBtn">ADD</button>
        </div>
      </div>

      <!-- Compute / clear -->
      <div class="btn-row" style="margin-bottom:8px">
        <button class="btn cal" id="pcalComputeBtn">COMPUTE CAL</button>
        <button class="btn" id="pcalClearBtn">CLEAR</button>
      </div>

      <!-- Results (hidden until computed) -->
      <div id="pcalResults" style="display:none">
        <div class="cal-status ok" id="pcalResultStatus">✓ Calibration active</div>
        <textarea id="pcalCode" class="pcal-result-ta" rows="6" readonly></textarea>
        <div class="btn-row" style="margin-top:6px">
          <button class="btn tare" id="pcalCopyBtn">COPY TO CLIPBOARD</button>
        </div>
      </div>

    </div><!-- pressure cal panel -->

  </div><!-- .rpanel -->

  <!-- Data log -->
  <div class="panel log-panel">
    <div class="log-hdr">
      <div class="ptitle">DATA LOG</div>
      <button class="smBtn" id="markBtn">MARK</button>
      <button class="smBtn" id="exportBtn">EXPORT CSV</button>
      <button class="smBtn" id="clearBtn">CLEAR</button>
    </div>
    <div class="tbl-wrap">
      <table>
        <thead><tr>
          <th>TIME</th><th>MEAS (bar)</th><th>PUMP EST (bar)</th>
          <th>RPM</th><th>SPEED %</th><th>WEIGHT (g)</th><th>EVENT</th>
        </tr></thead>
        <tbody id="logBody"></tbody>
      </table>
    </div>
  </div>

</div><!-- .grid -->

<script>
// ═══════════════════════════════════════════════════════════════════
//  CONFIG
// ═══════════════════════════════════════════════════════════════════
const MAX_PTS   = 600;
const Y_MAX     = 15;
const LOG_MAX   = 2000;

// Physical constants for raw-to-bar estimate used in pcal UI only
// K = LSB_MV/1000 * DIVIDER_SCALE = 0.003 * (37/27)
const K_VCNT = 0.003 * (37 / 27);   // V_sensor per ADC count

function rawToBarEst(raw) {
  const vSensor = raw * K_VCNT;
  const bar = (vSensor - 0.5) / 4.0 * 120.0;
  return Math.max(0, bar).toFixed(1);
}

// ═══════════════════════════════════════════════════════════════════
//  STATE
// ═══════════════════════════════════════════════════════════════════
let measBuf  = new Array(MAX_PTS).fill(null);
let pumpBuf  = new Array(MAX_PTS).fill(null);
let opvMarks = [];
let logRows  = [];
let t0       = Date.now();
let lastLogT = -999;
let peakBar  = 0;
let prevOpv  = false;
let lastD    = null;
let calPtCount = 0;
let pcalCalibrated = false;   // true once pcal_ok received

// ═══════════════════════════════════════════════════════════════════
//  WEBSOCKET
// ═══════════════════════════════════════════════════════════════════
const WS_URL = 'ws://' + location.hostname + '/ws';
let ws;
document.getElementById('wsAddr').textContent = WS_URL;

function connect() {
  ws = new WebSocket(WS_URL);
  ws.onopen = () => {
    document.getElementById('dot').classList.add('on');
    document.getElementById('connLabel').textContent = 'CONNECTED';
    document.getElementById('connLabel').style.color = '#00cc44';
  };
  ws.onclose = () => {
    document.getElementById('dot').classList.remove('on');
    document.getElementById('connLabel').textContent = 'RECONNECTING';
    document.getElementById('connLabel').style.color = '#555';
    setTimeout(connect, 1500);
  };
  ws.onmessage = e => { try { onData(JSON.parse(e.data)); } catch(_){} };
}

function send(o) {
  if (ws && ws.readyState === 1) ws.send(JSON.stringify(o));
}

// ═══════════════════════════════════════════════════════════════════
//  DATA HANDLER
// ═══════════════════════════════════════════════════════════════════
function onData(d) {

  // ── Pressure cal result message (sent separately) ────────────
  if (d.pcal_result !== undefined) {
    const code =
      '// Pressure Sensor Calibration\n' +
      '// Generated by PressureTester v5.0\n\n' +
      d.pcal_result + '\n\n' +
      '// Usage in readPressureBar():\n' +
      '//   bar = P_CAL_SCALE * raw_adc + P_CAL_OFFSET;';
    document.getElementById('pcalCode').value = code;
    document.getElementById('pcalResults').style.display = 'block';
    return;
  }

  lastD = d;
  const tSec = (Date.now() - t0) / 1000;

  measBuf.push(d.p_bar);  measBuf.shift();
  pumpBuf.push(d.p_pump); pumpBuf.shift();

  if (d.p_bar > peakBar) peakBar = d.p_bar;

  if (d.opv && !prevOpv) {
    opvMarks.push(MAX_PTS - 1);
    addRow(tSec, d, '★ OPV CRACKED', 'opv-row');
  }
  prevOpv = d.opv;

  if (tSec - lastLogT >= 1.0) {
    addRow(tSec, d, '');
    lastLogT = tSec;
  }

  // Pressure / pump stats
  document.getElementById('measBar').textContent  = d.p_bar.toFixed(2);
  document.getElementById('measPsi').textContent   = d.p_psi.toFixed(1) + ' psi';
  document.getElementById('pumpBar').textContent   = d.p_pump.toFixed(2);
  document.getElementById('rpmVal').textContent    = d.rpm;
  document.getElementById('peakVal').textContent   = peakBar.toFixed(2);
  document.getElementById('speedReadout').textContent =
    d.speed_pct + ' %  —  ' + d.rpm + ' RPM';

  // Chart title: flag when pressure calibration is active
  if (d.pcal_ok && !pcalCalibrated) {
    pcalCalibrated = true;
    document.getElementById('chartTitle').innerHTML =
      'LIVE PRESSURE &nbsp;— last 60 s &nbsp;' +
      '<span style="color:#2288ff">&#9644; MEASURED</span> &nbsp;' +
      '<span style="color:#dd4411">&#9644; PUMP CAPACITY EST.</span>' +
      ' &nbsp;<span style="color:#00cc44;font-size:9px">[P-CAL ACTIVE]</span>';
  }

  // OPV indicator
  const ov = document.getElementById('opvVal');
  if (d.opv) {
    ov.textContent = '! CRACKED'; ov.classList.add('cracked');
  } else {
    ov.textContent = d.p_bar > 0.5 ? 'HOLDING' : 'WAITING';
    ov.classList.remove('cracked');
  }

  // Weight display
  const wEl  = document.getElementById('weightVal');
  const wSub = document.getElementById('weightSub');
  if (d.cal_ok) {
    wEl.textContent = d.weight_g.toFixed(1) + ' g';
    wEl.classList.remove('uncal');
    wSub.textContent = 'calibrated (' + d.cal_pts + ' pts)';
  } else {
    wEl.textContent = '-- g';
    wEl.classList.add('uncal');
    wSub.textContent = d.cal_pts > 0
      ? d.cal_pts + ' pt(s) added — click COMPUTE CAL'
      : 'tare & calibrate below';
  }

  // Scale cal status badge
  if (d.cal_pts !== calPtCount) calPtCount = d.cal_pts;
  if (d.cal_ok) {
    const cs = document.getElementById('calStatus');
    cs.textContent = '✓ CALIBRATION ACTIVE — ' + d.cal_pts + ' point(s)';
    cs.className = 'cal-status ok';
  }

  // ── Pressure calibration state from ESP32 ──────────────────

  // Zero capture confirmed
  if (d.pcal_zero) {
    document.getElementById('pcalZeroOk').style.display = 'inline';
    document.getElementById('pcalZeroStatus').textContent = '✓ Zero captured';
    document.getElementById('pcalZeroStatus').className = 'cal-status ok';
  }

  // Armed — update live peak display
  if (d.pcal_armed) {
    const pd = document.getElementById('pcalPeakDisp');
    pd.textContent = 'Peak: raw=' + d.pcal_peak_raw +
                     '  ≈ ' + rawToBarEst(d.pcal_peak_raw) + ' bar (est)';
    pd.className = 'pcal-peak-disp armed';
  }

  // Peak grabbed / ready
  if (d.pcal_peak_ready) {
    const pd = document.getElementById('pcalPeakDisp');
    pd.textContent = '✓ Peak saved: raw=' + d.pcal_peak_raw +
                     '  ≈ ' + rawToBarEst(d.pcal_peak_raw) + ' bar (est)';
    pd.className = 'pcal-peak-disp ready';
    document.getElementById('pcalArmStatus').textContent = 'Peak saved — enter bar value below';
    document.getElementById('pcalArmStatus').className = 'cal-status ok';
    document.getElementById('pcalGrabBtn').disabled = true;
    document.getElementById('pcalArmBtn').classList.remove('armed');
  }

  // Calibration computed / active
  if (d.pcal_ok) {
    document.getElementById('pcalResultStatus').textContent =
      '✓ Calibration active — ' + d.pcal_count + ' point(s)';
    document.getElementById('pcalResultStatus').className = 'cal-status ok';
    document.getElementById('pcalResults').style.display = 'block';
    document.getElementById('pcalPtCount').textContent = d.pcal_count + '/6';
  }
}

// ═══════════════════════════════════════════════════════════════════
//  DATA LOG
// ═══════════════════════════════════════════════════════════════════
function addRow(tSec, d, event, cls) {
  const row = {
    t: tSec.toFixed(1),
    p_meas: d.p_bar, p_pump: d.p_pump,
    rpm: d.rpm, speed: d.speed_pct,
    weight: d.weight_g || 0,
    event
  };
  logRows.push(row);
  if (logRows.length > LOG_MAX) logRows.shift();

  const tb = document.getElementById('logBody');
  const tr = document.createElement('tr');
  if (cls) tr.className = cls;
  const wStr = (d.cal_ok && d.weight_g !== undefined)
    ? d.weight_g.toFixed(1)
    : '--';
  tr.innerHTML =
    `<td>${row.t}s</td><td>${d.p_bar.toFixed(3)}</td><td>${d.p_pump.toFixed(3)}</td>` +
    `<td>${d.rpm}</td><td>${d.speed_pct}</td><td>${wStr}</td><td>${event}</td>`;
  tb.appendChild(tr);
  while (tb.rows.length > 80) tb.deleteRow(0);
  tb.parentElement.scrollTop = 1e9;
}

// ═══════════════════════════════════════════════════════════════════
//  CHART
// ═══════════════════════════════════════════════════════════════════
const canvas = document.getElementById('chartCanvas');
const cx = canvas.getContext('2d');
let cW = 0, cH = 0;

function sizeCanvas() {
  const p = document.getElementById('chartPanel');
  const nw = p.clientWidth  - 20;
  const nh = p.clientHeight - 30;
  if (nw !== cW || nh !== cH) { cW = canvas.width = nw; cH = canvas.height = nh; }
}

function drawChart() {
  sizeCanvas();
  if (cW < 20 || cH < 20) return;

  const PL=48, PR=10, PT=10, PB=22;
  const W = cW-PL-PR, H = cH-PT-PB;

  cx.fillStyle = '#080808';
  cx.fillRect(0,0,cW,cH);

  const yTicks = [0,3,6,9,12,15];
  cx.font = '10px Courier New';
  cx.textAlign = 'right';
  for (const yv of yTicks) {
    const y = PT + H - (yv/Y_MAX)*H;
    cx.strokeStyle = yv === 9 ? '#1e2820' : '#151515';
    cx.lineWidth = yv === 9 ? 1.5 : 1;
    cx.setLineDash(yv === 9 ? [4,4] : []);
    cx.beginPath(); cx.moveTo(PL,y); cx.lineTo(PL+W,y); cx.stroke();
    cx.setLineDash([]);
    cx.fillStyle = yv === 9 ? '#2a4030' : '#333';
    cx.fillText(yv, PL-4, y+3);
  }
  { const y9 = PT + H - (9/Y_MAX)*H;
    cx.fillStyle='#1e3828'; cx.font='9px Courier New'; cx.textAlign='left';
    cx.fillText('9 bar (espresso)', PL+4, y9-3); }

  cx.setLineDash([3,3]);
  for (const idx of opvMarks) {
    const x = PL + (idx/(MAX_PTS-1))*W;
    cx.strokeStyle = 'rgba(255,170,0,0.35)';
    cx.lineWidth = 1;
    cx.beginPath(); cx.moveTo(x,PT); cx.lineTo(x,PT+H); cx.stroke();
  }
  cx.setLineDash([]);

  cx.save();
  cx.beginPath(); cx.rect(PL,PT,W,H); cx.clip();

  function plotLine(buf, color, fill) {
    let start = 0;
    while (start < buf.length && buf[start] === null) start++;
    if (start >= buf.length - 1) return;
    if (fill) {
      cx.beginPath();
      let first = true;
      for (let i = start; i < buf.length; i++) {
        if (buf[i] === null) continue;
        const x = PL + (i/(MAX_PTS-1))*W;
        const y = PT + H - Math.min(1,Math.max(0,buf[i]/Y_MAX))*H;
        if (first) { cx.moveTo(x,PT+H); cx.lineTo(x,y); first=false; }
        else cx.lineTo(x,y);
      }
      cx.lineTo(PL+((buf.length-1)/(MAX_PTS-1))*W, PT+H);
      cx.closePath();
      cx.fillStyle = fill; cx.fill();
    }
    cx.beginPath();
    cx.strokeStyle = color; cx.lineWidth = 2; cx.lineJoin = 'round';
    let first = true;
    for (let i = start; i < buf.length; i++) {
      if (buf[i] === null) { first=true; continue; }
      const x = PL + (i/(MAX_PTS-1))*W;
      const y = PT + H - Math.min(1,Math.max(0,buf[i]/Y_MAX))*H;
      if (first) { cx.moveTo(x,y); first=false; } else cx.lineTo(x,y);
    }
    cx.stroke();
  }

  plotLine(pumpBuf, '#cc3300', 'rgba(180,40,0,0.07)');
  plotLine(measBuf, '#1e88ff', 'rgba(20,100,255,0.10)');
  cx.restore();

  cx.strokeStyle='#282828'; cx.lineWidth=1;
  cx.beginPath();
  cx.moveTo(PL,PT); cx.lineTo(PL,PT+H); cx.lineTo(PL+W,PT+H); cx.stroke();

  cx.fillStyle='#2a2a2a'; cx.font='10px Courier New'; cx.textAlign='center';
  cx.fillText('← 60 s', PL+W/2, PT+H+14);

  function dotOnEdge(buf, color) {
    const last = buf[buf.length-1];
    if (last === null) return;
    const y = PT + H - Math.min(1,Math.max(0,last/Y_MAX))*H;
    cx.beginPath(); cx.arc(PL+W,y,3,0,Math.PI*2);
    cx.fillStyle = color; cx.fill();
    cx.fillStyle = color; cx.font='bold 10px Courier New'; cx.textAlign='left';
    cx.fillText(last.toFixed(1), PL+W+5, y+3);
  }
  dotOnEdge(pumpBuf, '#cc3300');
  dotOnEdge(measBuf, '#1e88ff');
}

// ═══════════════════════════════════════════════════════════════════
//  PUMP CONTROLS
// ═══════════════════════════════════════════════════════════════════
document.getElementById('speedSlider').addEventListener('input', function() {
  const pct = +this.value;
  const rpmEst = Math.round(pct * 33);
  document.getElementById('speedReadout').textContent = pct + ' %  —  ~' + rpmEst + ' RPM';
  send({cmd:'speed', val:pct});
});

document.getElementById('stopBtn').addEventListener('click', () => {
  document.getElementById('speedSlider').value = 0;
  document.getElementById('speedReadout').textContent = '0 %  —  0 RPM';
  send({cmd:'stop'});
});

document.getElementById('resetBtn').addEventListener('click', () => {
  peakBar = 0;
  document.getElementById('peakVal').textContent = '--';
  send({cmd:'reset_peak'});
});

// ═══════════════════════════════════════════════════════════════════
//  SCALE CONTROLS
// ═══════════════════════════════════════════════════════════════════

document.getElementById('tareBtn').addEventListener('click', () => {
  send({cmd:'tare'});
  document.getElementById('calPtList').innerHTML = '';
  document.getElementById('weightVal').textContent = '0.0 g';
  document.getElementById('weightVal').classList.add('uncal');
  document.getElementById('weightSub').textContent = 'tared — add weights below';
  const cs = document.getElementById('calStatus');
  cs.textContent = 'Tared. Place a known weight and click ADD.';
  cs.className = 'cal-status warn';
  calPtCount = 0;
});

document.getElementById('addCalBtn').addEventListener('click', () => {
  const v = parseFloat(document.getElementById('calWeight').value.trim());
  if (isNaN(v) || v <= 0) {
    document.getElementById('calStatus').textContent = '⚠ Enter a weight in grams first';
    document.getElementById('calStatus').className = 'cal-status warn';
    return;
  }
  send({cmd:'cal_point', val:v});
  const sp = document.createElement('span');
  sp.className = 'cal-tag';
  sp.textContent = v + 'g';
  document.getElementById('calPtList').appendChild(sp);
  document.getElementById('calWeight').value = '';
  const cs = document.getElementById('calStatus');
  cs.textContent = (calPtCount + 1) + ' point(s) — add more or click COMPUTE CAL';
  cs.className = 'cal-status warn';
});

document.getElementById('calWeight').addEventListener('keydown', e => {
  if (e.key === 'Enter') document.getElementById('addCalBtn').click();
});

document.getElementById('calComputeBtn').addEventListener('click', () => {
  send({cmd:'cal_compute'});
  const cs = document.getElementById('calStatus');
  cs.textContent = 'Computing…';
  cs.className = 'cal-status';
});

document.getElementById('calClearBtn').addEventListener('click', () => {
  send({cmd:'cal_clear'});
  document.getElementById('calPtList').innerHTML = '';
  document.getElementById('weightVal').textContent = '-- g';
  document.getElementById('weightVal').classList.add('uncal');
  document.getElementById('weightSub').textContent = 'tare & calibrate below';
  const cs = document.getElementById('calStatus');
  cs.textContent = 'Points cleared. Tare and start again.';
  cs.className = 'cal-status';
  calPtCount = 0;
});

// ═══════════════════════════════════════════════════════════════════
//  PRESSURE CALIBRATION CONTROLS
// ═══════════════════════════════════════════════════════════════════

// ① Capture zero
document.getElementById('pcalZeroBtn').addEventListener('click', () => {
  send({cmd:'pcal_zero'});
  document.getElementById('pcalZeroStatus').textContent = 'Capturing…';
  document.getElementById('pcalZeroStatus').className = 'cal-status warn';
});

// ② ARM spike
document.getElementById('pcalArmBtn').addEventListener('click', () => {
  send({cmd:'pcal_arm'});
  const btn = document.getElementById('pcalArmBtn');
  btn.textContent = 'ARMED…';
  btn.classList.add('armed');
  document.getElementById('pcalArmStatus').textContent = 'ARMED — pump up, then click GRAB PEAK';
  document.getElementById('pcalArmStatus').className = 'cal-status warn';
  document.getElementById('pcalGrabBtn').disabled = false;
  document.getElementById('pcalPeakDisp').textContent = 'Peak: watching...';
  document.getElementById('pcalPeakDisp').className = 'pcal-peak-disp armed';
});

// ② GRAB peak
document.getElementById('pcalGrabBtn').addEventListener('click', () => {
  send({cmd:'pcal_grab'});
  document.getElementById('pcalArmBtn').textContent = 'ARM SPIKE';
  document.getElementById('pcalArmBtn').classList.remove('armed');
  document.getElementById('pcalGrabBtn').disabled = true;
  document.getElementById('pcalArmStatus').textContent = 'Grabbing peak…';
  document.getElementById('pcalArmStatus').className = 'cal-status warn';
});

// ③ Add point
document.getElementById('pcalAddBtn').addEventListener('click', () => {
  const v = parseFloat(document.getElementById('pcalBarInput').value);
  if (isNaN(v) || v <= 0) {
    document.getElementById('pcalAddStatus').textContent = '⚠ Enter bar value first';
    document.getElementById('pcalAddStatus').className = 'cal-status warn';
    return;
  }
  send({cmd:'pcal_add', val:v});
  const sp = document.createElement('span');
  sp.className = 'cal-tag';
  sp.textContent = v.toFixed(1) + ' bar';
  document.getElementById('pcalPtList').appendChild(sp);
  document.getElementById('pcalBarInput').value = '';
  const cnt = document.getElementById('pcalPtList').children.length;
  document.getElementById('pcalPtCount').textContent = cnt + '/6';
  document.getElementById('pcalAddStatus').textContent =
    cnt + ' point(s) — ARM again for more, or COMPUTE';
  document.getElementById('pcalAddStatus').className = 'cal-status warn';
  // Reset arm/grab area for next spike
  document.getElementById('pcalArmBtn').textContent = 'ARM SPIKE';
  document.getElementById('pcalArmBtn').classList.remove('armed');
  document.getElementById('pcalArmStatus').textContent = 'ARM for next spike (or COMPUTE below)';
  document.getElementById('pcalArmStatus').className = 'cal-status';
  document.getElementById('pcalPeakDisp').textContent = '—';
  document.getElementById('pcalPeakDisp').className = 'pcal-peak-disp';
});

document.getElementById('pcalBarInput').addEventListener('keydown', e => {
  if (e.key === 'Enter') document.getElementById('pcalAddBtn').click();
});

// Compute
document.getElementById('pcalComputeBtn').addEventListener('click', () => {
  send({cmd:'pcal_compute'});
  document.getElementById('pcalResultStatus').textContent = 'Computing…';
  document.getElementById('pcalResultStatus').className = 'cal-status warn';
  document.getElementById('pcalResults').style.display = 'block';
});

// Clear
document.getElementById('pcalClearBtn').addEventListener('click', () => {
  send({cmd:'pcal_clear'});
  // Reset all UI state
  document.getElementById('pcalZeroOk').style.display = 'none';
  document.getElementById('pcalZeroStatus').textContent = 'Capture at atmosphere (0 bar)';
  document.getElementById('pcalZeroStatus').className = 'cal-status';
  document.getElementById('pcalArmBtn').textContent = 'ARM SPIKE';
  document.getElementById('pcalArmBtn').classList.remove('armed');
  document.getElementById('pcalGrabBtn').disabled = true;
  document.getElementById('pcalArmStatus').textContent = 'ARM → pump up → GRAB when peaked';
  document.getElementById('pcalArmStatus').className = 'cal-status';
  document.getElementById('pcalPeakDisp').textContent = '—';
  document.getElementById('pcalPeakDisp').className = 'pcal-peak-disp';
  document.getElementById('pcalAddStatus').textContent = 'Enter pump gauge value → ADD';
  document.getElementById('pcalAddStatus').className = 'cal-status';
  document.getElementById('pcalPtList').innerHTML = '';
  document.getElementById('pcalPtCount').textContent = '0/6';
  document.getElementById('pcalResults').style.display = 'none';
  document.getElementById('pcalCode').value = '';
  pcalCalibrated = false;
  document.getElementById('chartTitle').innerHTML =
    'LIVE PRESSURE &nbsp;— last 60 s &nbsp;' +
    '<span style="color:#2288ff">&#9644; MEASURED</span> &nbsp;' +
    '<span style="color:#dd4411">&#9644; PUMP CAPACITY EST.</span>';
});

// Copy to clipboard
document.getElementById('pcalCopyBtn').addEventListener('click', () => {
  const ta = document.getElementById('pcalCode');
  ta.select();
  navigator.clipboard.writeText(ta.value).catch(() => {
    try { document.execCommand('copy'); } catch(_) {}
  });
  const btn = document.getElementById('pcalCopyBtn');
  btn.textContent = '✓ COPIED!';
  setTimeout(() => { btn.textContent = 'COPY TO CLIPBOARD'; }, 2000);
});

// ═══════════════════════════════════════════════════════════════════
//  LOG CONTROLS
// ═══════════════════════════════════════════════════════════════════
document.getElementById('markBtn').addEventListener('click', () => {
  if (!lastD) return;
  const tSec = (Date.now() - t0) / 1000;
  addRow(tSec, lastD, '◆ MANUAL MARK', 'mark-row');
});

document.getElementById('exportBtn').addEventListener('click', () => {
  const lines = logRows.map(r =>
    `${r.t},${r.p_meas.toFixed(3)},${r.p_pump.toFixed(3)},${r.rpm},${r.speed},${r.weight.toFixed(1)},"${r.event}"`
  );
  const csv = 'time_s,meas_bar,pump_est_bar,rpm,speed_pct,weight_g,event\n' + lines.join('\n');
  const a   = document.createElement('a');
  a.href    = URL.createObjectURL(new Blob([csv],{type:'text/csv'}));
  a.download= 'gaggia_test_' + new Date().toISOString().slice(0,19).replace(/:/g,'-') + '.csv';
  a.click();
});

document.getElementById('clearBtn').addEventListener('click', () => {
  logRows=[]; opvMarks=[]; peakBar=0; prevOpv=false;
  measBuf = new Array(MAX_PTS).fill(null);
  pumpBuf = new Array(MAX_PTS).fill(null);
  document.getElementById('logBody').innerHTML='';
  document.getElementById('peakVal').textContent='--';
});

// ═══════════════════════════════════════════════════════════════════
//  ANIMATION LOOP + BOOT
// ═══════════════════════════════════════════════════════════════════
(function loop() { drawChart(); requestAnimationFrame(loop); })();
connect();
</script>
</body>
</html>
)rawhtml";
