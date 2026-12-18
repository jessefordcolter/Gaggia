# Decisions queue

The one file for decisions waiting on the owner. It's rewritten each round, and settled items move to `ROADMAP.md`. Older rounds are in the Git history.

**Open: 1**

---

## 1. Gaggia's product photo in the public repo (V-23)

**You asked: should these be removed, and what's the risk?**

**Yes, I'd remove the photo. The risk is small, but removing it costs almost nothing.** I'm not a lawyer, so this is a practical view:

| What could happen | How likely |
|---|---|
| Nothing | By far the most likely. It's a small hobby project that isn't selling anything |
| Gaggia asks GitHub to take it down | Unlikely. GitHub normally gives you about a day to remove it, and hides the repo only if you don't |
| A claim for money | Very unlikely, but possible in principle, because we have no permission on file |

**Your own diagrams are fine to keep.** Only the photo of the machine is Gaggia's, and it's in one more place than the roadmap listed:

| File | What's in it | Fix |
|---|---|---|
| `0-wiring.png` | Your wiring diagram, with the photo beside it | Crop the photo off |
| `overview.jpg` | Your seven states, with a small copy of the photo | Cover the photo |
| `GaggiaSchematics.key` | The same photo inside the Keynote file | Delete it in Keynote and save. I can't edit that file safely |

**The old versions stay in the Git history.** Removing them there means rewriting every commit and breaking the commit numbers our docs refer to. I wouldn't do that unless Gaggia asks.

- **My pick:** I crop the two images, and you delete the photo from the Keynote file. All files are in `hardware/schematics/`.

**Note:**

- Do nothing, these arent my files, they are screen grabs from someone else's YouTube video. 
