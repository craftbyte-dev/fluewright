# fluewright

Scaling, tuning and pipe schedules for the flue work of a pipe organ.

Give it a specification of an organ (its pitch, temperament and
temperature, its divisions and their wind, and every flue stop with its
footage, scale and mouth) and it works out what a pipe maker and a voicer
need: the speaking length, diameter, mouth width, cut-up and flue of every
pipe, the Ising number each pipe will speak at on its wind, the wind the
organ uses and the blower to feed it, the sheet metal the stops take, and
the beats a tuner counts to set the temperament.

## What it does

- **Pitch and footage.** Keys by Helmholtz name (`C`, `c'`, `g'''`) or
  scientific pitch (`C4`), footages as engraved (`8'`, `2 2/3'`, `1 3/5'`)
  and kept as exact fractions, so a tierce is the fifth harmonic and not a
  number close to it. Mutations are tuned pure against the 8 foot unless
  asked to be tempered.
- **Temperaments.** A circle of twelve fifths, each narrowed by a part of
  the Pythagorean or syntonic comma, checked to close. Equal,
  Pythagorean, quarter and sixth comma meantone, Werckmeister III,
  Kirnberger III, Vallotti, Young II and Kellner are built in; any other
  is written fifth by fifth (`1/4 PC`, `1/6 SC`, `schisma`, `pure`,
  `rest`).
- **Tuning card.** The bearing octave note by note, the fifths and fourths
  to set it with and the beats each should make, and the check thirds.
- **Scales.** Töpfer's normal scale and so many half tones either side
  of it, a diameter at C halving on a given pipe, or a table of diameters
  at a few keys with the rest filled in. Every pipe is reported against
  the normal scale.
- **Lengths.** Speaking length from the frequency, the speed of sound at
  the tuning temperature and an end correction in diameters, for open and
  stopped pipes.
- **Mouths.** Mouth width as a part of the circumference, cut-up and flue
  as parts of the mouth width, either fixed or graded from bass to
  treble. Ising's number for every pipe shows where it will overblow or
  speak slowly.
- **Mixtures.** Compositions written break by break, checked for order,
  for ranks running off the top and for rows that climb instead of
  breaking back, and scheduled row by row.
- **Borrowing.** Stops taken from another rank by extension (a pedal 8
  foot from the 16 foot) or by transmission from another division. The
  source rank is extended to cover them.
- **Wind.** The air every stop uses for a held chord, and a blower sized
  for the full organ with a quarter in hand.
- **Metal.** Sheet area and weight of every metal stop, by alloy and
  thickness.
- **Drift.** How far the flues go sharp or flat as the building warms or
  cools, about three cents a degree.
- **Check.** Warnings for pipes that will overblow or speak slowly, with
  a graded cut-up that would put both ends of the rank right, pipes too
  small to make, scale tables that lurch, climbing mixture rows and wolf
  fifths.

## Command line

```
fluewright stoplist examples/village-church.toml
fluewright stoplist examples/north-german.toml --format json
fluewright schedule examples/village-church.toml Great "Open Diapason"
fluewright schedule examples/north-german.toml Hauptwerk "Mixtur V" --format csv
fluewright schedule examples/baroque-positive.toml Manual Gedackt -f json
fluewright tune --temperament "werckmeister iii" --pitch 415 --from f
fluewright tune --spec examples/baroque-positive.toml
fluewright temperaments
fluewright wind examples/village-church.toml --notes 10 --pedal-notes 2
fluewright metal examples/north-german.toml
fluewright drift examples/village-church.toml --low 5 --high 25 --step 5
fluewright check examples/village-church.toml
```

Exit status is `0` when the command ran, `1` when it could not do what was
asked (a bad specification, a stop that is not there, or warnings from
`check`) and `2` for a mistake on the command line.

A schedule reads like this:

```
Great, Twelfth 2 2/3' (open, normal -2 HT)
a' = 415 Hz at 16 degrees, werckmeister iii, mutations pure

key        Hz   length  diameter   mouth  cut-up   flue  ising      HT
C        186.33    810.4      62.6    49.1    12.3   0.49   3.13    -2.0  overblowing
C#       196.30    768.4      59.9    47.0    11.8   0.47   3.11    -2.0  overblowing
```

## Specifications

```toml
[organ]
name = "St Mary, Thornby Moor"
builder = "after Forster and Andrews"
pitch = 440            # a' in hertz
temperature = 17       # degrees the organ is tuned at
temperament = "equal"  # or { name = "mine", fifths = ["1/4 PC", ...] }
mutations = "pure"     # or "tempered"

[[division]]
name = "Great"
compass = "C-g'''"     # the default; "C-f'" for a division called Pedal
wind = "85mm"          # water gauge; also 3.5in, 830Pa, 8.3mbar

[[division.stop]]
name = "Open Diapason"
footage = "8'"
construction = "open"  # or "stopped"
scale = "normal +2"    # or "148mm halving on 17" or "C 148mm, c 92mm, c' 55mm"
mouth = "1/4"          # part of the circumference
cut_up = "0.34 to 0.2" # part of the mouth width, bass to treble
flue = "1/110"         # part of the mouth width
correction = 1.66      # end correction in diameters
alloy = "spotted"      # plain, tin, 75% tin, zinc, copper
sheet = "2mm"          # thickness of the largest pipe
compass = "c'-g'''"    # for a short stop

[[division.stop]]
name = "Principal"
footage = "4'"
borrow = "Open Diapason"     # an extension of another rank
borrow_division = "Great"    # when it is in another division

[[division.mixture]]
name = "Mixture III"
scale = "-1 HT"
cut_up = "0.27 to 0.17"
breaks = [
  { from = "C", ranks = ["1 1/3'", "1'", "2/3'"] },
  { from = "c", ranks = ["2'", "1 1/3'", "1'"] },
]
```

Only the organ's `name`, each division's `name`, and each stop's `name`
and `footage` are required. Mistakes are reported with the division, the
stop and the field, or the line and column for TOML syntax.

The `examples` directory has three organs: a Victorian parish church
organ of two manuals and pedal, a five stop chamber positive at a' = 415
in Kirnberger III, and a north German organ of three divisions in
Werckmeister III. All three check clean.

## The arithmetic

- Normal scale: the 8 foot C is 155.5 mm and the diameter halves on the
  seventeenth pipe, so each semitone narrows by the sixteenth root of a
  half. A scale `+n HT` gives each pipe the normal diameter of the pipe
  `n` semitones lower.
- Speed of sound: 331.3 m/s times the square root of one plus the
  temperature over 273.15.
- Speaking length: half (open) or a quarter (stopped) of the wavelength,
  less the end correction times the diameter. The defaults are 5/3 of a
  diameter open and 0.8 stopped; builders who work to their own rule set
  `correction`.
- Ising's number: the jet speed from the wind pressure, times the square
  root of the flue over the cube of the cut-up, divided by the frequency.
  Near 2 a pipe speaks fully, above 3 it tends to overblow and below 1.5
  it speaks slowly.
- Flow: the flue area times the jet speed times a discharge coefficient
  of 0.65.

## Development

```
cargo fmt --all -- --check
cargo clippy --all-targets -- -D warnings
cargo test
FLUEWRIGHT_UPDATE=1 cargo test --test cli   # rewrite the golden files
cargo llvm-cov --summary-only
```

Rust 1.84 or later. The tests live in `tests/`, with golden reports in
`tests/testdata`. CI runs on Linux, Windows and macOS and checks every
example organ.
