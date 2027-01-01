# repertory-bridge

The L2 constitutive bridge of REPERTORY, the SuperInstance swarm runtime for
Jetson AGX Thor.

REPERTORY's architecture guide puts the constitutive bridge at layer 2 and
calls it **"the one missing build"**: a layer that declares shared units, so
that eleven crates stop being metaphors for each other. This repository is
that layer, in the two slices that are pure mathematics over recorded data
and therefore are **not** blocked on a model server, a GPU, or anyone's word.

| crate | carries | runtime dependencies |
|---|---|---|
| [scene-thermo](crates/scene-thermo) | the temperature field: exploration T x load T x residency heat, with the three temperatures independently settable and logged | none |
| [seam-ledger](crates/seam-ledger) | the seam ledger: Hodge decomposition per scene, leak localisation to a seam, and judgment keys where two judges disagree without corrupting the record | none |

**Runtime dependencies: zero.** Both crates have an empty `[dependencies]`
section. The one third-party crate in the repository,
`entropy-conservation-rs`, is a **dev-dependency** of `seam-ledger` and is
used only to measure the prior art; it does not reach a consumer's build.

## The three acceptance tests

The guide attaches three named acceptance tests to the bridge. They are the
gate for this repository, and each one is a test that asserts rather than
merely runs.

| guide | test | asserts |
|---|---|---|
| (a) three temperatures independently settable and logged | scene-thermo `acceptance_a_three_temperatures_are_independently_settable_and_logged` | setting one temperature leaves the other two untouched, the product follows, and every accepted change produces exactly one ordered log entry |
| (b) harmonic energy of a whisper leak reproduced by a fixture | seam-ledger `acceptance_b_harmonic_energy_of_a_whisper_leak_is_reproduced_by_a_fixture` | the sealed fixture's sha256 matches, the energies match the sealed expectations bit-for-bit, and the leak is localised to the seam the whisper actually crossed |
| (c) two judges on one key are a disagreement, not corruption | seam-ledger `acceptance_c_two_judges_on_one_key_are_a_disagreement_not_corruption` | the second judge yields a disagreement outcome that is not flagged as corruption, both readings survive in the ledger, and the one true corruption (one judge changing its value) is refused with nothing written |

## Measured results

Measured on a Jetson AGX Thor (aarch64, Linux) with rustc 1.101.0, and
re-checked on the minimum supported toolchain, rustc 1.74.

| quantity | gate | measured |
|---|---|---|
| acceptance (a) | passes | field and log both asserted, not merely run |
| acceptance (b) | passes | energies bit-exact against the sealed fixture |
| acceptance (c) | passes | both readings kept, corruption refused |
| SHA-256 against the FIPS 180-4 vectors | bit-exact | **0** deviation |
| fixture seal (sha256 + byte length) | exact | **0** deviation |
| the split is Pythagorean | 1e-12 | **0** deviation |
| prior art's harmonic energy on a balanced transfer | 4.242640687119285 | **4.242640687119285** |
| this crate's harmonic energy on the same transfer | exactly 0 | **0** |

## Prior art, and the decision to implement the split here

Checked on crates.io on 2027-01-01, every probe carrying a `User-Agent`:

| crate | status |
|---|---|
| `scene-thermo` | **free** (404 with a JSON error body) |
| `seam-ledger` | **free** (404 with a JSON error body) |
| `entropy-conservation-rs` 0.1.0 | exists - the fleet's Hodge implementation, zero dependencies. **Cited, measured, and not used at runtime.** |
| `entropy-conservation` 0.1.1 | exists - carries `ndarray`, `serde`, `serde_json` and `thiserror`, so the zero-dependency law forbids it |
| `lau-sheaf-cohomology` 0.1.1 | exists - the guide's sheaf machinery, but its **published** artifact depends on `serde` and `serde_json`, so the zero-dependency law forbids it |
| `qthe` 2.0.0 | exists - the quorum cells the guide calls "quthe" (a typo). The cells live here. |
| `si-renyi-entropy` 0.1.0 | exists - the wardrobe entropy the guide calls "si-renyi" |
| `heat` 0.0.1 | exists, and is a placeholder package. The heat law the guide means is `heat-spectral` 0.2.1 |

Two measurements decided the Hodge question, and both are reproducible from
this repository:

1. The prior art applies the gradient projection to the whole matrix rather
   than to its antisymmetric part, so a perfectly balanced pairwise transfer
   leaves a residual and a **non-zero** harmonic energy - 4.242640687119285
   where this crate reports exactly 0. A leak detector built on it fires on
   every ordinary transfer.
2. Its harmonic mass does not localise. On the whisper-leak scene the
   largest harmonic cell is not the seam the whisper crossed, so an auditor
   pointed at that cell is pointed at the wrong seam.

Both are asserted in `crates/seam-ledger/tests/prior_art.rs`, against the
real published crate.

## The fixture, and the seal

The whisper-leak fixture is
`crates/seam-ledger/tests/fixtures/whisper_leak.fx`, generated by
`tools/oracle_hodge.py` - an independent implementation of the
decomposition, written from the mathematics rather than from the Rust source,
so that agreement between the two is evidence and not tautology. Its
expectations are sealed in `whisper_leak.registration.json` by sha256 and
byte length, and the acceptance test **refuses to run** if the bytes moved.

The registration also records the fixture's mtime, following the jev-garden
doctrine. Git does not carry mtimes, so that half of the seal cannot be
checked after a clone; it is asserted only when `REPERTORY_STRICT_SEAL=1` is
set in the environment. The sha256 and the byte length are the durable seal
and are always checked.

The CI runs the oracle against the committed fixture as a cross-kernel
check, so the Rust implementation and the Python implementation are compared
on every push.

## What this repository is NOT

* It is not REPERTORY. There is no `superinstance-thor/` tree, no
  `repertory` crate, and no MCP surface here. This is the L2 bridge only.
* It is not a model runtime. Nothing here loads a model, a LoRA, or a GPU.
* It is not a secrecy mechanism. `seam-ledger` cannot tell you that a
  whisper *should* have been private; it can tell you that entropy crossed a
  seam that did not balance.
* It is not the caster, the wardrobe, the governor, or the judge. It carries
  the units those layers would share, and nothing else.

## Honest limits

* The residency heat levels (1.0 / 0.5 / 0.25) are a documented choice, not
  a reading. The guide fixes the product but not the units, and nobody has
  measured them.
* The leak threshold is the caller's. The guide's rule is "harmonic != 0 ->
  W1 leak"; this crate knows a scene's scale, the caller does.
* Nothing here was measured against a live scene. There is no live scene:
  the runtime the guide assumes is not running on this box.
* The SHA-256 is implemented here rather than taken from a crate, because
  the zero-dependency law forbids the alternatives in this family. It is
  pinned to the FIPS 180-4 vectors, and those vectors are what the seal
  leans on.

## Licence

MIT. See [LICENSE](LICENSE).
