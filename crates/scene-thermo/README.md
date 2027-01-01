# scene-thermo

The temperature field of the REPERTORY L2 constitutive bridge:
**exploration T x load T x residency heat**, with the three temperatures
independently settable and logged.

This is acceptance test **(a)** of the architecture guide, as a crate:

> (a) a scene's three temperatures are independently settable and logged

## What it guarantees

* **Independence.** Setting the exploration temperature cannot change the
  load temperature or the residency heat. The field's members are private
  for exactly that reason: the guide's sketch makes them public, but a
  public member can be written without a log entry.
* **A log.** Every accepted change produces exactly one entry, in order,
  carrying the component, the value before and after, and the effective
  temperature at that moment.
* **Fail-closed.** A negative or non-finite temperature is refused with a
  typed error. Nothing is coerced, nothing is logged, and the field is left
  exactly as it was.

## Example

```@
use scene_thermo::{ResidencyHeat, SceneThermo};

let mut scene = SceneThermo::new("tape-commit-abc123", 0.8, 0.5, ResidencyHeat::Warm)?;
assert_eq!(scene.effective(), 0.8 * 0.5 * 1.0);

let event = scene.set_exploration(0.25)?;
assert_eq!(event.sequence(), 1);
assert_eq!(scene.field().load(), 0.5);                    // untouched
assert_eq!(scene.field().residency(), ResidencyHeat::Warm); // untouched
assert_eq!(scene.events().len(), 1);
# Ok::<(), scene_thermo::ThermoError>(())
```

## The residency heat

The guide names this state "from OpenConstruct: Warm | Cooling | Cold" and
ties it to LRU eviction by heat rather than by age. It is a categorical
state, so it is an enum, and its numeric temperature is:

| state | heat level |
|---|---|
| Warm | 1.0 |
| Cooling | 0.5 |
| Cold | 0.25 |

The floor is 0.25 and not 0.0 on purpose: a cold costume still costs a
load, and a field that could reach zero would silence a role forever.

**These numbers are a choice, not a measurement.** The guide fixes the
product and not the units. Nothing on this box has measured them, and the
claim map for the guide records this as an open decision for Casey.

## Prior art

Checked on crates.io on 2027-01-01, every probe carrying a `User-Agent`:

| crate | status |
|---|---|
| `scene-thermo` | **free** (404 with a JSON error body) |
| `heat` 0.0.1 | exists - "Placeholder package for heat". A placeholder, not a build. |
| `heat-spectral` 0.2.1 | exists - heat diffusion on graphs and the Fiedler value. This is the heat law the guide means in its failure-modes table, and it is **not** the residency heat. |
| `lau-thermal-rl` | the Boltzmann casting law the exploration temperature comes from; not a dependency here, because this crate carries the temperature, not the caster |
| `thermal-equilibrium` | the workload-temperature law; likewise cited, not depended on |

The residency heat the guide attributes to OpenConstruct does not exist in
the fleet: a code search across the organisation for the word "Cooling"
returns prose, not an implementation. That is why the state is defined here,
and why the levels are documented as a choice.

## What it is NOT

* Not the wardrobe: it does not load, evict, or schedule adapters.
* Not the caster: it carries the exploration temperature a Boltzmann caster
  would use; it does not cast.
* Not a measurement: nothing here was read off the Thor.

## Licence

MIT.
