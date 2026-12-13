// ─────────────────────────────────────────────────────────────────────────────
// PressureTester  v5.0 — pressure sensor calibration added
// Target : ESP32 DevKit V1
//
// Both HX711 boards share a single SCLK line.  The bogde library cannot
// handle this because it reads each chip sequentially — clock pulses meant
// for chip A also advance chip B into a corrupt state.
//
// Fix: custom readBothRaw() that pulses SCLK once and samples both DOUT
// pins per bit, so both boards are always in sync.
//
// Pressure calibration workflow:
//   1. Click CAPTURE ZERO at atmosphere (0 bar).
//   2. Click ARM SPIKE, pump a bike pump to target pressure, let go.
//   3. Click GRAB PEAK once the gauge needle peaks then falls.
//   4. Enter the bar value the gauge reached → ADD.
//   5. Repeat steps 2–4 for up to 6 points.
//   6. Click COMPUTE CAL — constants appear in the UI ready to copy.
//
// Hardware connections:
//   ─── Pressure sensor (XDB401) ─────────────────────────────────────────────
//   Sensor red    → 5V (VIN)
//   Sensor black  → GND
//   Sensor yellow → [R1 10kΩ] → ADS1015 A0  →  [R2 27kΩ] → GND
//
//   ─── ADS1015 ADC ──────────────────────────────────────────────────────────
//   VDD→3.3V  GND→GND  SCL→GPIO22  SDA→GPIO21  ADDR→GND (addr 0x48)
//
//   ─── Pump FG304 ───────────────────────────────────────────────────────────
//   Red(PWR_VCC)→24V+  Black(PWR_GND)→24V−
//   Orange(SPEED_IN)→GPIO25  Brown(0V)→ESP GND  Green(DIR)→GPIO26
//   Yellow(TACHO)→[10kΩ/27kΩ divider]→GPIO35
//
//   ─── HX711 (two boards, shared SCLK) ─────────────────────────────────────
//   VCC(red)→3.3V   GND(black)→GND
//   SCLK(green)→GPIO14  (BOTH boards)
//   DOUT_A(yellow#1)→GPIO32   DOUT_B(yellow#2)→GPIO33
// ─────────────────────────────────────────────────────────────────────────────

#include <Arduino.h>
#include <WiFi.h>
#include <AsyncTCP.h>
#include <ESPAsyncWebServer.h>
#include <ArduinoJson.h>
#include <Wire.h>
#include <Adafruit_ADS1X15.h>

#include "web_ui.h"

// ─── WiFi AP credentials ─────────────────────────────────────────
static const char* AP_SSID = "GaggiaTester";
static const char* AP_PASS = "CHANGE_ME";  // redacted for the public repo (D-006); set locally, 8+ chars

// ─── Pump pins ───────────────────────────────────────────────────
#define PIN_SPEED_DAC  25
#define PIN_DIR        26
#define PIN_TACHO      35

// ─── HX711 pins ──────────────────────────────────────────────────
#define PIN_HX_SCLK   14
#define PIN_HX_DOUT_A 32
#define PIN_HX_DOUT_B 33
#define CAL_MAX_PTS    6

// ─── ADS1015 ─────────────────────────────────────────────────────
Adafruit_ADS1015 ads;
static const int   CH_PRESSURE   = 0;
static const float DIVIDER_SCALE = 37.0f / 27.0f;   // R1=10k, R2=27k  → ×(37/27)
static const float LSB_MV        = 3.0f;             // GAIN_TWOTHIRDS: 3 mV/count
static const float V_ZERO        = 0.5f;             // nominal sensor 0-bar voltage
static const float V_FULL        = 4.5f;             // nominal sensor full-scale voltage
static const float RANGE_MPA     = 12.0f;            // sensor full-scale pressure

// ─── OPV ─────────────────────────────────────────────────────────
static const float CRACK_DROP_BAR = 0.8f;

// ─── TACHO ───────────────────────────────────────────────────────
volatile uint32_t tachoCount = 0;
IRAM_ATTR void tachoISR() { tachoCount++; }

// ═════════════════════════════════════════════════════════════════
//  DUAL HX711 — simultaneous read over shared SCLK
//
//  Protocol: pulse SCLK 24 times, reading both DOUT pins each pulse.
//  One extra pulse sets gain=128 on channel A (standard for load cells).
//  Data format: 24-bit offset binary → XOR 0x800000 → signed int24
//               → sign-extend to int32.
// ═════════════════════════════════════════════════════════════════

inline bool hx711BothReady() {
    return digitalRead(PIN_HX_DOUT_A) == LOW &&
           digitalRead(PIN_HX_DOUT_B) == LOW;
}

bool readBothRaw(long &ra, long &rb, uint32_t timeout_ms = 500) {
    uint32_t t = millis();
    while (!hx711BothReady()) {
        if (millis() - t > timeout_ms) {
            Serial.println("[HX711] timeout waiting for DOUT LOW");
            return false;
        }
    }

    noInterrupts();
    long va = 0, vb = 0;
    for (int i = 0; i < 24; i++) {
        digitalWrite(PIN_HX_SCLK, HIGH);
        delayMicroseconds(1);
        va = (va << 1) | digitalRead(PIN_HX_DOUT_A);
        vb = (vb << 1) | digitalRead(PIN_HX_DOUT_B);
        digitalWrite(PIN_HX_SCLK, LOW);
        delayMicroseconds(1);
    }
    // 25th pulse → sets gain=128, channel A for both boards
    digitalWrite(PIN_HX_SCLK, HIGH);
    delayMicroseconds(1);
    digitalWrite(PIN_HX_SCLK, LOW);
    delayMicroseconds(1);
    interrupts();

    // Convert offset-binary → signed 24-bit → sign-extend to 32-bit
    va ^= 0x800000L;
    vb ^= 0x800000L;
    if (va & 0x800000L) va |= (long)0xFF000000;
    if (vb & 0x800000L) vb |= (long)0xFF000000;

    ra = va;
    rb = vb;
    return true;
}

bool readBothAvg(long &ra, long &rb, int n = 6) {
    long sa = 0, sb = 0;
    for (int i = 0; i < n; i++) {
        long a, b;
        if (!readBothRaw(a, b, 600)) return false;
        sa += a; sb += b;
    }
    ra = sa / n;
    rb = sb / n;
    return true;
}

void hx711PowerCycle() {
    digitalWrite(PIN_HX_SCLK, HIGH);
    delay(1);
    digitalWrite(PIN_HX_SCLK, LOW);
    delay(500);
}

// ═════════════════════════════════════════════════════════════════
//  WEIGHT CALIBRATION STATE
// ═════════════════════════════════════════════════════════════════
struct CalPoint { long raw_rel; float grams; };
static CalPoint calPts[CAL_MAX_PTS];
static int      calCount     = 0;
static float    calSlope     = 1.0f;
static float    calIntercept = 0.0f;
static bool     calValid     = false;
static long     tare_a       = 0;
static long     tare_b       = 0;
static long     raw_a_last   = 0;
static long     raw_b_last   = 0;

// ═════════════════════════════════════════════════════════════════
//  PRESSURE CALIBRATION STATE
//
//  Workflow: capture zero → arm peak → grab peak → add point (repeat) → compute
//
//  Math:
//    K = LSB_MV/1000 × DIVIDER_SCALE  [V_sensor per ADC count]
//    Linear regression of (raw, bar) pairs gives slope_r [bar/count],
//    intercept_r [bar].
//
//    Physical constants derived:
//      raw_zero  = −intercept_r / slope_r
//      V_ZERO    = raw_zero × K                [V at 0 bar]
//      V_SENS    = K / slope_r                 [V per bar]
// ═════════════════════════════════════════════════════════════════
#define PCAL_MAX_PTS  6

struct PCalPoint { int16_t raw_adc; float bar; };
static PCalPoint pCalPts[PCAL_MAX_PTS];
static int       pCalCount      = 0;
static int16_t   pCalZeroRaw    = 0;
static bool      pCalZeroSet    = false;
static bool      pCalArmed      = false;
static int16_t   pCalPeakRaw    = 0;
static bool      pCalPeakReady  = false;
static float     pCalSlope      = 0.0f;
static float     pCalIntercept  = 0.0f;
static bool      pCalValid      = false;
static int16_t   lastRawADC     = 0;
static char      pCalResultStr[260] = "";  // formatted "#define ..." constants

// ─── Machine state ───────────────────────────────────────────────
struct State {
    float    p_bar      = 0.0f;
    float    p_psi      = 0.0f;
    float    p_pump     = 0.0f;
    uint32_t rpm        = 0;
    uint8_t  speed_pct  = 0;
    bool     opv        = false;
    float    peak_bar   = 0.0f;
    float    weight_g   = 0.0f;
    uint8_t  cal_points = 0;
    bool     cal_valid  = false;
};
static State state;

// ─── Web server + WebSocket ──────────────────────────────────────
AsyncWebServer server(80);
AsyncWebSocket ws("/ws");

// ─────────────────────────────────────────────────────────────────
//  readPressureBar()
//  Returns calibrated bar if pcal is valid, otherwise falls back to
//  nominal sensor constants.  Also tracks peak for armed spike capture.
// ─────────────────────────────────────────────────────────────────
float readPressureBar() {
    lastRawADC = ads.readADC_SingleEnded(CH_PRESSURE);

    // Track peak while armed for pressure calibration
    if (pCalArmed && lastRawADC > pCalPeakRaw) {
        pCalPeakRaw = lastRawADC;
    }

    if (pCalValid) {
        float bar = pCalSlope * (float)lastRawADC + pCalIntercept;
        return bar < 0.0f ? 0.0f : bar;
    }

    // Nominal calculation (pre-calibration)
    float v_adc    = (float)lastRawADC * (LSB_MV / 1000.0f);
    float v_sensor = constrain(v_adc * DIVIDER_SCALE, V_ZERO, V_FULL);
    return (v_sensor - V_ZERO) / (V_FULL - V_ZERO) * RANGE_MPA * 10.0f;
}

void setPumpSpeed(uint8_t pct) {
    state.speed_pct = constrain(pct, 0, 100);
    uint8_t dacVal  = (uint8_t)((float)state.speed_pct / 100.0f * 255.0f);
    dacWrite(PIN_SPEED_DAC, dacVal);
    float v_cmd  = (float)dacVal / 255.0f * 3.3f;
    float rpmEst = (v_cmd / 5.0f) * 5000.0f;
    state.p_pump = (rpmEst / 5000.0f) * 12.0f;
}

// ─── Weight: Tare ─────────────────────────────────────────────────
void tareScales() {
    Serial.println("[Scale] Taring...");
    if (!readBothAvg(tare_a, tare_b, 8)) {
        Serial.println("[Scale] Tare FAILED — check wiring");
        return;
    }
    raw_a_last = tare_a;
    raw_b_last = tare_b;
    calCount = 0; calValid = false;
    state.cal_points = 0; state.cal_valid = false; state.weight_g = 0.0f;
    Serial.printf("[Scale] Tared  A=%ld  B=%ld\n", tare_a, tare_b);
}

// ─── Weight: Add calibration point ───────────────────────────────
void addCalPoint(float known_g) {
    if (calCount >= CAL_MAX_PTS) { Serial.println("[Scale] Cal table full"); return; }
    long ra, rb;
    if (!readBothAvg(ra, rb, 6)) { Serial.println("[Scale] Cal point read FAILED"); return; }
    long raw_rel = (ra - tare_a) + (rb - tare_b);
    long delta_a = ra - tare_a;
    long delta_b = rb - tare_b;
    calPts[calCount++] = { raw_rel, known_g };
    state.cal_points = calCount;
    Serial.printf("[Scale] Cal pt %d  g=%.1f  raw_rel=%ld  dA=%ld  dB=%ld\n",
                  calCount, known_g, raw_rel, delta_a, delta_b);
}

// ─── Weight: Compute calibration ─────────────────────────────────
void computeCalibration() {
    if (calCount < 1) { Serial.println("[Scale] No cal points"); return; }
    int n = calCount + 1;
    float sumX=0, sumY=0, sumXY=0, sumX2=0;
    for (int i = 0; i < calCount; i++) {
        float x = (float)calPts[i].raw_rel;
        float y = calPts[i].grams;
        sumX += x; sumY += y; sumXY += x*y; sumX2 += x*x;
    }
    float denom = (float)n * sumX2 - sumX * sumX;
    if (fabsf(denom) < 1.0f) { Serial.println("[Scale] Cal degenerate"); return; }
    calSlope     = ((float)n * sumXY - sumX * sumY) / denom;
    calIntercept = (sumY - calSlope * sumX) / (float)n;
    calValid = true; state.cal_valid = true;
    Serial.printf("[Scale] Cal OK  slope=%.8f  intercept=%.3f\n", calSlope, calIntercept);
}

// ═════════════════════════════════════════════════════════════════
//  PRESSURE CALIBRATION FUNCTIONS
// ═════════════════════════════════════════════════════════════════

// Step 1 — capture ADC reading at atmosphere (0 bar gauge)
void capturePressureZero() {
    int16_t raw    = ads.readADC_SingleEnded(CH_PRESSURE);
    pCalZeroRaw    = raw;
    pCalZeroSet    = true;
    lastRawADC     = raw;
    float K        = (LSB_MV / 1000.0f) * DIVIDER_SCALE;
    Serial.printf("[PCal] Zero captured: raw=%d  V_sensor=%.4fV\n",
                  pCalZeroRaw, (float)pCalZeroRaw * K);
}

// Step 2a — begin tracking peak (call when about to pump up)
void armPressureCal() {
    pCalPeakRaw   = lastRawADC;   // start from current reading
    pCalArmed     = true;
    pCalPeakReady = false;
    Serial.printf("[PCal] Armed — tracking peak from raw=%d\n", pCalPeakRaw);
}

// Step 2b — save current peak and disarm (call after pump released and needle peaked)
void grabPressurePeak() {
    pCalArmed     = false;
    pCalPeakReady = (pCalPeakRaw > pCalZeroRaw + 5);  // sanity: peak must be above zero
    if (pCalPeakReady) {
        Serial.printf("[PCal] Peak grabbed: raw=%d\n", pCalPeakRaw);
    } else {
        Serial.println("[PCal] Peak too close to zero — pump harder first");
    }
}

// Step 3 — add (peak_raw, known_bar) as a calibration point
void addPCalPoint(float known_bar) {
    if (!pCalZeroSet)   { Serial.println("[PCal] Capture zero first (Step 1)"); return; }
    if (!pCalPeakReady) { Serial.println("[PCal] No peak grabbed (Step 2)");    return; }
    if (pCalCount >= PCAL_MAX_PTS) { Serial.println("[PCal] Table full — clear first"); return; }
    pCalPts[pCalCount++] = { pCalPeakRaw, known_bar };
    pCalPeakReady = false;
    Serial.printf("[PCal] Added pt %d: raw=%d  bar=%.2f\n",
                  pCalCount, pCalPeakRaw, known_bar);
}

// Compute linear regression and output C++ constants
void computePressureCal() {
    int n = pCalCount + (pCalZeroSet ? 1 : 0);
    if (n < 2) {
        Serial.println("[PCal] Need at least: zero + 1 spike point");
        return;
    }

    float sumX=0, sumY=0, sumXY=0, sumX2=0;

    // Include zero point (0 bar at pCalZeroRaw)
    if (pCalZeroSet) {
        float x = (float)pCalZeroRaw, y = 0.0f;
        sumX += x; sumY += y; sumXY += x*y; sumX2 += x*x;
    }
    // Include captured spike points
    for (int i = 0; i < pCalCount; i++) {
        float x = (float)pCalPts[i].raw_adc;
        float y = pCalPts[i].bar;
        sumX += x; sumY += y; sumXY += x*y; sumX2 += x*x;
    }

    float fn    = (float)n;
    float denom = fn * sumX2 - sumX * sumX;
    if (fabsf(denom) < 0.1f) {
        Serial.println("[PCal] Degenerate — points are collinear or too close");
        return;
    }

    pCalSlope     = (fn * sumXY - sumX * sumY) / denom;
    pCalIntercept = (sumY - pCalSlope * sumX) / fn;
    pCalValid     = true;

    // Derive physical sensor constants
    float K           = (LSB_MV / 1000.0f) * DIVIDER_SCALE;   // V_sensor per count
    float raw_zero_c  = -pCalIntercept / pCalSlope;            // count at 0 bar
    float v_zero_c    = raw_zero_c * K;                        // V at 0 bar
    float v_sens_c    = K / pCalSlope;                         // V per bar

    // Build compact result string (\\n → literal \n → JSON newline escape)
    snprintf(pCalResultStr, sizeof(pCalResultStr),
        "#define P_CAL_SCALE   %.7ff\\n"
        "#define P_CAL_OFFSET  %.5ff\\n"
        "#define V_ZERO        %.5ff\\n"
        "#define V_SENSITIVITY %.7ff",
        pCalSlope, pCalIntercept, v_zero_c, v_sens_c);

    // ── Serial output ──────────────────────────────────────────
    Serial.println();
    Serial.println("[PCal] ══════════ PRESSURE CALIBRATION RESULTS ══════════");
    Serial.printf("[PCal]  Points used: %d  (zero + %d spike)\n", n, pCalCount);
    Serial.printf("[PCal]  bar = %.7f * raw_adc + (%.5f)\n", pCalSlope, pCalIntercept);
    Serial.println("[PCal]");
    Serial.println("[PCal]  ── config.h constants ────────────────────────────");
    Serial.println("[PCal]");
    Serial.println("[PCal]  // Direct calibration (replaces nominal constants)");
    Serial.printf("[PCal]  #define P_CAL_SCALE   %.7ff   // bar per ADC count\n", pCalSlope);
    Serial.printf("[PCal]  #define P_CAL_OFFSET  %.5ff   // bar offset\n",        pCalIntercept);
    Serial.println("[PCal]");
    Serial.println("[PCal]  // Physical sensor constants");
    Serial.printf("[PCal]  #define V_ZERO        %.5ff   // V at 0 bar\n",        v_zero_c);
    Serial.printf("[PCal]  #define V_SENSITIVITY %.7ff   // V per bar\n",          v_sens_c);
    Serial.println("[PCal] ═══════════════════════════════════════════════════");
    Serial.println();
}

// Reset all pressure calibration state
void clearPressureCal() {
    pCalCount     = 0;
    pCalZeroSet   = false;
    pCalArmed     = false;
    pCalPeakRaw   = 0;
    pCalPeakReady = false;
    pCalValid     = false;
    pCalResultStr[0] = '\0';
    Serial.println("[PCal] Cleared");
}

// ─── Broadcast ───────────────────────────────────────────────────
void broadcastState() {
    if (ws.count() == 0) return;

    // ── Main state message (≤ 400 bytes) ──────────────────────
    char buf[420];
    snprintf(buf, sizeof(buf),
        "{\"p_bar\":%.3f,\"p_psi\":%.2f,\"p_pump\":%.3f,"
        "\"rpm\":%lu,\"speed_pct\":%u,\"opv\":%s,\"peak_bar\":%.3f,"
        "\"weight_g\":%.1f,\"cal_pts\":%u,\"cal_ok\":%s,"
        "\"pcal_zero\":%s,\"pcal_armed\":%s,"
        "\"pcal_peak_raw\":%d,\"pcal_peak_ready\":%s,"
        "\"pcal_count\":%u,\"pcal_ok\":%s}",
        state.p_bar, state.p_psi, state.p_pump,
        (unsigned long)state.rpm, state.speed_pct,
        state.opv       ? "true" : "false", state.peak_bar,
        state.weight_g, state.cal_points,
        state.cal_valid ? "true" : "false",
        pCalZeroSet     ? "true" : "false",
        pCalArmed       ? "true" : "false",
        (int)pCalPeakRaw,
        pCalPeakReady   ? "true" : "false",
        (uint8_t)pCalCount,
        pCalValid       ? "true" : "false");
    ws.textAll(buf);

    // ── Pressure cal results (sent when available, ~180 bytes) ─
    if (pCalValid && pCalResultStr[0]) {
        char rbuf[340];
        snprintf(rbuf, sizeof(rbuf), "{\"pcal_result\":\"%s\"}", pCalResultStr);
        ws.textAll(rbuf);
    }
}

// ─── WebSocket handler ───────────────────────────────────────────
void onWsEvent(AsyncWebSocket*, AsyncWebSocketClient*, AwsEventType type,
               void*, uint8_t* data, size_t len)
{
    if (type != WS_EVT_DATA) return;
    StaticJsonDocument<192> doc;
    if (deserializeJson(doc, data, len) != DeserializationError::Ok) return;
    const char* cmd = doc["cmd"] | "";

    // Weight scale
    if      (strcmp(cmd, "speed")        == 0) setPumpSpeed((uint8_t)(int)doc["val"]);
    else if (strcmp(cmd, "stop")         == 0) setPumpSpeed(0);
    else if (strcmp(cmd, "reset_peak")   == 0) state.peak_bar = 0.0f;
    else if (strcmp(cmd, "tare")         == 0) tareScales();
    else if (strcmp(cmd, "cal_point")    == 0) addCalPoint((float)(double)doc["val"]);
    else if (strcmp(cmd, "cal_compute")  == 0) computeCalibration();
    else if (strcmp(cmd, "cal_clear")    == 0) {
        calCount=0; calValid=false;
        state.cal_points=0; state.cal_valid=false; state.weight_g=0.0f;
    }
    // Pressure calibration
    else if (strcmp(cmd, "pcal_zero")    == 0) capturePressureZero();
    else if (strcmp(cmd, "pcal_arm")     == 0) armPressureCal();
    else if (strcmp(cmd, "pcal_grab")    == 0) grabPressurePeak();
    else if (strcmp(cmd, "pcal_add")     == 0) addPCalPoint((float)(double)doc["val"]);
    else if (strcmp(cmd, "pcal_compute") == 0) computePressureCal();
    else if (strcmp(cmd, "pcal_clear")   == 0) clearPressureCal();
}

// ─────────────────────────────────────────────────────────────────
void setup() {
    Serial.begin(115200);
    delay(300);
    Serial.println("\n[PressureTester] v5.0 booting...");

    // Pump
    dacWrite(PIN_SPEED_DAC, 0);
    pinMode(PIN_DIR, OUTPUT);
    digitalWrite(PIN_DIR, LOW);
    pinMode(PIN_TACHO, INPUT);
    attachInterrupt(digitalPinToInterrupt(PIN_TACHO), tachoISR, RISING);

    // ADS1015
    Wire.begin();
    if (ads.begin()) {
        ads.setGain(GAIN_TWOTHIRDS);
        Serial.println("[OK] ADS1015 ready  (GAIN_TWOTHIRDS, LSB=3mV)");
    } else {
        Serial.println("[WARN] ADS1015 not found — check I2C wiring");
    }

    // HX711
    pinMode(PIN_HX_SCLK,   OUTPUT);
    pinMode(PIN_HX_DOUT_A, INPUT);
    pinMode(PIN_HX_DOUT_B, INPUT);
    digitalWrite(PIN_HX_SCLK, LOW);
    hx711PowerCycle();
    Serial.println("[OK] HX711 initialized  (SCLK=14  DOUT_A=32  DOUT_B=33)");

    long ta, tb;
    if (readBothAvg(ta, tb, 3)) {
        Serial.printf("[HX711] Startup read  A=%ld  B=%ld\n", ta, tb);
    } else {
        Serial.println("[HX711] WARNING — no response from one or both boards");
    }

    // WiFi AP
    WiFi.softAP(AP_SSID, AP_PASS);
    Serial.printf("[WiFi] SSID: %s  IP: %s\n", AP_SSID,
                  WiFi.softAPIP().toString().c_str());

    server.on("/", HTTP_GET, [](AsyncWebServerRequest* req){
        req->send_P(200, "text/html", INDEX_HTML);
    });
    ws.onEvent(onWsEvent);
    server.addHandler(&ws);
    server.begin();
    Serial.println("[OK] Server running  →  http://192.168.4.1");
}

// ─────────────────────────────────────────────────────────────────
void loop() {
    static uint32_t lastSampleMs = 0;
    static uint32_t lastTachoMs  = 0;
    static float    prevBar      = 0.0f;

    uint32_t now = millis();

    // TACHO
    if (now - lastTachoMs >= 500) {
        noInterrupts(); uint32_t p = tachoCount; tachoCount=0; interrupts();
        state.rpm = (uint32_t)((float)p * 2.0f * 60.0f / 32.0f);
        if (state.rpm > 0) state.p_pump = (state.rpm / 5000.0f) * 12.0f;
        lastTachoMs = now;
    }

    // HX711 — non-blocking: only read when both boards have fresh data
    if (hx711BothReady()) {
        long a, b;
        if (readBothRaw(a, b, 20)) {
            raw_a_last = a;
            raw_b_last = b;
            if (calValid) {
                long raw_rel   = (raw_a_last - tare_a) + (raw_b_last - tare_b);
                state.weight_g = calSlope * (float)raw_rel + calIntercept;
            }
        }
    }

    // Pressure + broadcast at 10 Hz
    if (now - lastSampleMs >= 100) {
        lastSampleMs = now;

        float bar       = readPressureBar();
        state.p_bar     = bar;
        state.p_psi     = bar * 14.5038f;

        if (bar > state.peak_bar) state.peak_bar = bar;

        if (prevBar > 2.0f && (prevBar - bar) >= CRACK_DROP_BAR)
            state.opv = true;
        else if (bar < 0.5f)
            state.opv = false;
        prevBar = bar;

        broadcastState();
    }

    ws.cleanupClients();
}
