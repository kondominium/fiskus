// Disclaimer: independent reference engine, not official BMF or ELSTER software, not tax advice.
// Haftungsausschluss: unabhängige Referenzimplementierung, keine offizielle Software des BMF oder von ELSTER, keine Steuerberatung.
//! Exhaustive sweep of the public API: every whole euro from 0 to 2 000 000, for every listed year
//! and both filings. It checks invariants that the property tests sample only at random. Run it in
//! release mode with `make test-exhaustive`.
#![expect(
    clippy::expect_used,
    reason = "a sweep is a test: an income the API must accept but refuses fails it"
)]

use fiskus::{
    Cents, FilingStatus, FilingUnit, TaxYear, assess, basic_allowance_eur, explain,
    solidarity_free_threshold_eur, solidarity_surcharge, tariff_zones,
};

/// The top of the sweep, in whole euros.
const TOP_EUR: i128 = 2_000_000;
/// One euro in cents. The tax may rise by at most this much for one more euro of income.
const ONE_EURO_CENTS: i128 = 100;
/// The full rate of the solidarity surcharge, in permille (5.5 %, § 4 SolZG).
const FULL_RATE_PERMILLE: i128 = 55;

fn unit(filing: FilingStatus, euros: i128) -> FilingUnit {
    FilingUnit {
        filing,
        taxable_income: Cents::from_euros(euros),
    }
}

/// Sweeps one year and one filing, every whole euro from 0 to the top.
fn sweep(year: TaxYear, filing: FilingStatus) {
    let zones = tariff_zones(year);
    let allowance = basic_allowance_eur(year);
    let threshold =
        solidarity_free_threshold_eur(year, filing).map(|eur| Cents::from_euros(eur).get());
    // The tax and the tariff basis of the previous income.
    let mut previous: Option<(i128, i128)> = None;
    let mut previous_surcharge: Option<i128> = None;

    for euros in 0..=TOP_EUR {
        let income = unit(filing, euros);
        let Ok(assessment) = assess(year, &income) else {
            // Only a year without zones may refuse an income above its allowance.
            assert!(
                zones.is_empty() && euros > allowance,
                "{year:?} {filing:?} {euros} €: assess refused an income it should tax"
            );
            previous = None;
            previous_surcharge = None;
            continue;
        };
        let tax = assessment.income_tax.get();
        let explanation = explain(year, &income).expect("explain accepts what assess accepts");
        let basis = explanation.tariff_basis_eur;
        let doubling = match filing {
            FilingStatus::Single => 1,
            FilingStatus::Joint => 2,
        };

        // The tax never falls. Inside a block of the tariff basis it is flat. Across an edge it
        // rises by at most one euro per euro of tariff basis, doubled for joint filing. A year
        // without table steps moves its basis one euro per euro of income, so this is the one-euro
        // bound; a year with table steps (§ 32a Abs. 2 EStG, VZ 2003) jumps at each block edge.
        if let Some((previous_tax, previous_basis)) = previous {
            assert!(
                tax >= previous_tax,
                "{year:?} {filing:?} {euros} €: tax fell"
            );
            if basis == previous_basis {
                assert_eq!(
                    tax, previous_tax,
                    "{year:?} {filing:?} {euros} €: tax not flat inside a block"
                );
            }
            assert!(
                tax - previous_tax <= (basis - previous_basis) * ONE_EURO_CENTS * doubling,
                "{year:?} {filing:?} {euros} €: tax rose by more than one euro per euro of tariff basis"
            );
        }
        previous = Some((tax, basis));

        // Explanation agrees with the assessment: the tax on the basis, doubled for joint filing.
        assert_eq!(
            tax,
            explanation.basis_tax_eur * doubling * 100,
            "{year:?} {filing:?} {euros} €: explain disagrees with assess"
        );
        assert_eq!(
            assessment.zone_number,
            explanation.zone.map(|zone| zone.number),
            "{year:?} {filing:?} {euros} €: zone differs between assess and explain"
        );

        // The zone is the last zone of the table whose start the tariff basis has reached.
        let expected_zone = zones
            .iter()
            .rev()
            .find(|zone| zone.from_eur <= explanation.tariff_basis_eur)
            .map(|zone| zone.number);
        assert_eq!(
            explanation.zone.map(|zone| zone.number),
            expected_zone,
            "{year:?} {filing:?} {euros} €: zone is not the one tariff_zones gives"
        );

        // Joint tax is twice the single tax on the rounded-down half of the income.
        if filing == FilingStatus::Joint {
            let half = unit(FilingStatus::Single, euros / 2);
            let single = assess(year, &half).expect("a half of a taxed income is taxed");
            assert_eq!(
                tax,
                2 * single.income_tax.get(),
                "{year:?} {euros} €: joint tax is not twice the tax on half"
            );
        }

        // The surcharge is zero at and below its threshold, never above the full rate, and it
        // never falls as the income tax rises.
        if let Some(surcharge) = solidarity_surcharge(year, filing, assessment.income_tax) {
            let surcharge = surcharge.get();
            assert!(
                surcharge >= 0,
                "{year:?} {filing:?} {euros} €: negative surcharge"
            );
            assert!(
                surcharge <= tax * FULL_RATE_PERMILLE / 1000,
                "{year:?} {filing:?} {euros} €: surcharge above the full rate"
            );
            if let Some(threshold) = threshold
                && tax <= threshold
            {
                assert_eq!(
                    surcharge, 0,
                    "{year:?} {filing:?} {euros} €: surcharge below the threshold"
                );
            }
            if let Some(previous) = previous_surcharge {
                assert!(
                    surcharge >= previous,
                    "{year:?} {filing:?} {euros} €: surcharge fell"
                );
            }
            previous_surcharge = Some(surcharge);
        }
    }
}

#[test]
fn every_whole_euro_up_to_the_top_is_consistent_for_every_year() {
    for year in TaxYear::ALL {
        for filing in [FilingStatus::Single, FilingStatus::Joint] {
            sweep(year, filing);
        }
    }
}
