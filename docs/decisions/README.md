# Decision records

`ROADMAP.md` §13 is the authoritative index of every decision (`D-###`). A decision gets a record here only when its rationale is longer than one line (§13 rule, roadmap v1.10.3). If this folder and §13 disagree, §13 wins and the record is fixed. §13 holds a one- or two-line summary; since roadmap 1.42.0 the full text is in the record, under *In full*. Replaced decisions leave §13, except for the line that says what replaced them (D-107).

Each record has: **Status** (accepted, amended, superseded, with dates and roadmap versions) · **Decision** (pointer to §13) · **Context** · **Rationale** · **Consequences** (where it shows up: sections, limits `L-##`, tasks) · **Alternatives rejected**.

Records never restate limit values. They link to `L-##` in §5.2, which owns the numbers.

| Record | Topic |
|---|---|
| [D-016](D-016.md) | Check valve between pump and boiler |
| [D-021](D-021.md) | Wetted-path materials *(superseded by D-065)* |
| [D-051](D-051.md) | FG304 brown wire left unconnected |
| [D-053](D-053.md) | FG304 direction hard-wired forward |
| [D-054](D-054.md) | Relief-valve self-test service mode |
| [D-055](D-055.md) | No permanent brew-head sensor in v1 |
| [D-056](D-056.md) | Thread standard *(superseded by D-057)* |
| [D-057](D-057.md) | Threads measured, not assumed |
| [D-058](D-058.md) | MAX6675 as the thermocouple amplifier |
| [D-059](D-059.md) | Solenoid switched by the RobotDyn triac module |
| [D-060](D-060.md) | One boiler thermocouple + manual-reset cutout |
| [D-061](D-061.md) | Reference gauge is a cross-check |
| [D-062](D-062.md) | No shut-off relay; thermal backstop |
| [D-065](D-065.md) | Wetted path with the stock braided hose |
| [D-066](D-066.md) | Thermal backstop parts: 15 A fuse, 170 °C manual-reset cutout |
| [D-068](D-068.md) | Pump speed by PWM + RC filter (DAC as upgrade) |
| [D-069](D-069.md) | Early teardown of the machine |
| [D-071](D-071.md) | Machine power supply: IRM-90-24ST, fused branch, TSR 1-2450E for 5 V |
| [D-074](D-074.md) | Pressure tester as a bench tool over the real firmware *(superseded by D-075)* |
| [D-075](D-075.md) | One bench console for the whole build |
| [D-076](D-076.md) | Status LEDs: three red, on/off *(supersedes D-030)* |
| [D-077](D-077.md) | Units and hardware boundaries |
| [D-078](D-078.md) | Plant model is no_std |
| [D-079](D-079.md) | Blackpill ↔ ESP32-C3 UART configuration |
| [D-080](D-080.md) | Link CRC: 16-bit, Koopman 0xD175 |
| [D-082](D-082.md) | Pump speed cap and brewing envelope |
| [D-083](D-083.md) | Safety supervisor rules: pressure sensor fault, clearing, solenoid, steam cap |
| [D-085](D-085.md) | Boiler fill management |
| [D-086](D-086.md) | State machine refinements |
| [D-088](D-088.md) | The relief valve releases expanding water |
| [D-089](D-089.md) | Flushing |
| [D-101](D-101.md) | When the heating and dry-run checks apply |
| [D-103](D-103.md) | How the boiler is kept full |
| [D-109](D-109.md) | Rear service connector, 8 pins |
| [D-110](D-110.md) | ESP32-C3 in a rear vent hole |
