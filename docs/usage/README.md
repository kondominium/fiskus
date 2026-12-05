# Using fiskus

This page is for developers and agents who call fiskus from Rust. It describes what the crate does today, and how to call it. For the reasoning behind the figures, read the [guide](../guides/how-income-taxes-are-calculated-in-germany.md). For the formulas, read [Formulas](../formulas/grundfreibetrag.md).

## Install

Add fiskus to a project with cargo:

```sh
cargo add fiskus
```

This writes the entry to `Cargo.toml`:

```toml
[dependencies]
fiskus = "0.1.0-dev"
```

## What it computes

- `assess` returns the income tax (Einkommensteuer) for taxable income (zu versteuerndes Einkommen, zvE) under the tariff of § 32a EStG, for single and joint filing, with the average and marginal rates and the number of the zone. It has every number a caller needs.
- `explain` returns the steps behind that tax: the basis, the zone, the unrounded tax, and the citation of the year's tariff. It does not repeat the tax or the rates. Its `Display` writes the steps as text.
- `tariff_zones` returns the zones of a year. `basic_allowance_eur` returns its basic allowance.
- `solidarity_surcharge` returns the solidarity surcharge (Solidaritätszuschlag) for a year, a filing status and an income tax, with the year's free threshold (Freigrenze). It returns `None` for a year without a threshold. `solidarity_free_threshold_eur` and `solidarity_source` give the threshold and its citation.

Every year fiskus lists is in `TaxYear::ALL`. A year without tariff zones returns its basic allowance as tax-free, and reports an income above it as outside the implemented range.

fiskus does not compute taxable income yet. You pass it in as an amount.

## Choose a year

`TaxYear` has one variant per listed year. Pick one from the list, or look it up by calendar year:

```rust
use fiskus::TaxYear;

let latest = *TaxYear::ALL.last().expect("at least one year is listed");
let by_number = TaxYear::from_year(latest.year()); // Some(latest)
let unknown = TaxYear::from_year(0);              // None
```

## Quick start

The example below uses the basic allowance of the latest year, so it stays correct when a year is added. It returns zero tax, because the zone of zero tax runs up to the allowance.

```rust
use fiskus::{Cents, Error, FilingStatus, FilingUnit, TaxYear, assess, basic_allowance_eur};

fn main() -> Result<(), Error> {
    let year = *TaxYear::ALL.last().expect("at least one year is listed");
    let unit = FilingUnit {
        filing: FilingStatus::Single,
        taxable_income: Cents::from_euros(basic_allowance_eur(year)),
    };

    let assessment = assess(year, &unit)?;
    assert_eq!(assessment.income_tax, Cents::new(0));
    Ok(())
}
```

In a checkout of the repository, run the examples with `cargo run --example income_tax` and `cargo run --example explain_tax`, or with `make run-example-income-tax` and `make run-example-explain-tax`.

## Inputs

The filing unit (Veranlagungseinheit) is `FilingUnit`. It has two fields:

| Field | Type | Meaning |
|---|---|---|
| `filing` | `FilingStatus` | `Single` (single assessment, Einzelveranlagung) or `Joint` (joint assessment, Zusammenveranlagung) |
| `taxable_income` | `Cents` | Taxable income (zu versteuerndes Einkommen), in cents |

Build an amount from euros with `Cents::from_euros(12_348)`, or from cents with `Cents::new(1_234_800)`. Fractions of a euro are rounded down before the tariff applies, as § 32a Abs. 1 Satz 1 EStG requires. An amount of 1 000.99 € is taken as 1 000 €.

## Outputs

`assess` returns an `Assessment`:

| Field | Type | Meaning |
|---|---|---|
| `taxable_income` | `Cents` | Taxable income, rounded down to whole euros |
| `income_tax` | `Cents` | Tariff tax (tarifliche Einkommensteuer), whole euros |
| `average_rate` | `f64` | Average tax rate (Durchschnittssteuersatz), a ratio of one, `0.0` for zero income |
| `marginal_rate` | `f64` | Marginal tax rate (Grenzsteuersatz), a ratio of one, `0.0` in the zero zone |
| `zone_number` | `Option<u8>` | Number of the zone that applies (§ 32a Abs. 1 EStG), `None` in the zero zone |
| `solidarity_surcharge` | `Option<Cents>` | Solidarity surcharge (§ 4 SolZG) on the income tax, computed by the same function as `solidarity_surcharge`. `None` for a year without a surcharge, such as VZ 2003. Zero at or below the free threshold. Not in the published `0.1.0-dev` crate: it arrives in the next release |

The rates are `f64`, because they are ratios and not money. The tax is always `Cents`.

`explain` returns an `Explanation`. Its fields are the year, the filing status, the basis (`basis_eur`), the basis after the table step (`tariff_basis_eur`), the basic allowance (`basic_allowance_eur`), the zone (`zone`, a `ZoneStep` or `None` in the zero zone), the unrounded tax (`unrounded_basis_tax`, a `Fraction`), the tax on the basis rounded down (`basis_tax_eur`), and `source` (a `Source` with the citation, the source and the archived copy, or `None` for a year without zones). It has no income tax and no rates: take those from `assess`.

## Errors

`assess` and `explain` return `Result<_, Error>`:

| Error | When |
|---|---|
| `NegativeTaxableIncome` | `taxable_income` is below zero. An input error, never a zero tax |
| `OutsideImplementedRange { taxable_income_eur }` | The income is above the basic allowance, and fiskus cannot compute its tax: the year has no tariff zones, or the amount is too large for `i128` |

`Error` implements `std::error::Error` and `Display`. Match on the variant, not on the message.

```rust
use fiskus::{assess, Cents, Error, FilingStatus, FilingUnit, TaxYear};

let year = *TaxYear::ALL.last().unwrap();
let unit = FilingUnit {
    filing: FilingStatus::Single,
    taxable_income: Cents::new(-1),
};
match assess(year, &unit) {
    Ok(assessment) => println!("tax: {}", assessment.income_tax.whole_euros()),
    Err(Error::NegativeTaxableIncome) => println!("fix the input"),
    Err(error) => println!("cannot compute: {error}"),
}
```

## Rates and explanations

The rates come with the tax, from `assess`. The steps come from `explain`, and only when you need them.

```rust
use fiskus::{Cents, FilingStatus, FilingUnit, TaxYear, assess, explain};

let year = *TaxYear::ALL.last().unwrap();
let unit = FilingUnit {
    filing: FilingStatus::Single,
    taxable_income: Cents::from_euros(1_000_000),
};
let assessment = assess(year, &unit).unwrap();
println!("zone {:?}, marginal rate {:.1} %", assessment.zone_number, assessment.marginal_rate * 100.0);

let explanation = explain(year, &unit).unwrap();
print!("{explanation}");
```

`explain` writes its steps as text with `Display`. The text costs nothing unless it is formatted.

## Solidarity surcharge

`assess` returns the solidarity surcharge in `Assessment.solidarity_surcharge`, from the next release. The published `0.1.0-dev` crate has only the function below. Use `assess` when you have a filing unit. The function `solidarity_surcharge` does the same calculation from an income tax amount you already have, without running the tariff:

```rust
use fiskus::{Cents, FilingStatus, TaxYear, solidarity_surcharge};

let year = *TaxYear::ALL.last().expect("at least one year is listed");
let surcharge = solidarity_surcharge(year, FilingStatus::Single, Cents::from_euros(1_000_000));
println!("{:?}", surcharge.map(|cents| cents.whole_euros()));
```

Both give the same figure for the same income tax. The threshold of the year comes from its rule file. For a year without one, the result is `None`. See the [rates and surcharge](../guides/how-income-taxes-are-calculated-in-germany.md#rates-and-surcharge-steuersatz-und-solidaritätszuschlag) section.

## What is not in fiskus yet

- Taxable income from income (§ 2 EStG), allowances, special expenses and child allowances.
- The special cases of § 32a Abs. 1 Satz 2 EStG and the tariff for a surviving spouse.
- Church tax (Kirchensteuer).
- Solidarity surcharge for VZ 2003, until its statute or payroll table is archived.

## Stability

The API may change before 0.1.0 is released. The variants of `TaxYear` grow with each year. Match on them with a fallback arm, so a new year does not break your code.
