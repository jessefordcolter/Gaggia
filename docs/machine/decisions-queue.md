# Decisions queue

The one file for decisions waiting on the owner (D-095). It's rewritten each round, and settled items move to `ROADMAP.md` §13 or to the document that owns the topic. Older rounds are in the Git history.

**Open: 1**

## 1. Drop L-12 (heater not heating) and let L-09 cover it? (P1.9, safety)

- **Problem:** L-12 can almost never act. A dead heater also means "the reading rose too little", so L-09 latches F02 after 15 to 30 s, long before L-12's 90 s. F05 "check fuse" would never be shown.
- **Why they can't be told apart:** a dead heater, a loose thermocouple and a stuck one all look like a reading that ignores the heat.
- **My pick:** drop L-12 and F05. F02 then means "the boiler doesn't follow the heat: check the fuse, the cutout and the thermocouple".
- **Alternative:** keep both, and make L-09 wait until L-12 has had its 90 s. Not recommended: a loose thermocouple would keep the heater on for 90 s.

L-12 isn't built. Safety doesn't depend on the choice: the heater is cut either way.
