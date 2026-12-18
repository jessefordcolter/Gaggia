# Decisions queue

The one file for decisions waiting on the owner (D-095). It's rewritten each round, and settled items move to `ROADMAP.md` §13 or to the document that owns the topic. Older rounds are in the Git history.

**Open: 2.** Both are already in the code, and neither blocks anything.

## 1. What a phase's exit conditions count from (P1.7)

- **Choice:** time counts from the start of the **phase**; volume and weight count from the start of the **shot**.
- **Reason:** it matches how people describe a shot: "fill for 10 s", "stop at 36 g".
- **Alternative:** count volume per phase too. A phase could then say "10 mL more", but the final target would depend on the phases before it.

## 2. Hot water until V-10 is measured (P1.7)

- **Choice:** hot water from the wand uses the flush values: 3 mL/s, at most 3 bar.
- **Reason:** §3.6 asks for a low flow, and for a low pressure when the knob is closed. The real values wait for V-10 (hot water on the stock machine).
- **Alternative:** no hot water until V-10. Safer on paper, but both ceilings are already gentle and every limit still applies.
