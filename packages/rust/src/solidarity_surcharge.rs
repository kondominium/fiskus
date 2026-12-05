// Disclaimer: independent reference engine, not official BMF or ELSTER software, not tax advice.
// Haftungsausschluss: unabhängige Referenzimplementierung, keine offizielle Software des BMF oder von ELSTER, keine Steuerberatung.
use crate::params;
use crate::{Cents, FilingStatus, Source, TaxYear};

/// Solidarity surcharge (Solidaritätszuschlag, § 4 SolZG) on the income tax of one filing unit.
///
/// The surcharge is the year's full rate (5.5 %) of the income tax. In the mitigation zone it is
/// capped at the year's mitigation rate of the amount by which the income tax exceeds the free
/// threshold (Freigrenze) of § 3 Abs. 3 SolZG. The mitigation rate is 20 % up to VZ 2020 and 11.9 %
/// from VZ 2021. The threshold is the year's own figure: the single threshold for single filing,
/// and the joint one for joint filing. The result is in cents, rounded down.
///
/// The statute that sets the threshold is returned by [`solidarity_source`].
///
/// Returns `None` for a year without a `[solidarity]` table in `rules/`, which today is VZ 2003
/// only. Its statute and PAP are not archived, and the BMF calculator returns no figure for it, so
/// that year has no surcharge figure rather than a guessed one.
///
/// # Examples
///
/// ```
/// use fiskus::{solidarity_surcharge, Cents, FilingStatus, TaxYear};
///
/// let year = *TaxYear::ALL.last().unwrap();
/// let surcharge = solidarity_surcharge(year, FilingStatus::Single, Cents::from_euros(1_000_000));
/// assert!(surcharge.is_some());
/// ```
#[must_use]
pub fn solidarity_surcharge(
    year: TaxYear,
    filing: FilingStatus,
    income_tax: Cents,
) -> Option<Cents> {
    let solidarity = params::solidarity_for(year)?;
    let threshold_eur = match filing {
        FilingStatus::Single => solidarity.free_threshold_single_eur,
        FilingStatus::Joint => solidarity.free_threshold_joint_eur,
    };
    Some(surcharge_above(
        income_tax,
        Cents::from_euros(threshold_eur),
        solidarity.full_rate_permille,
        solidarity.mitigation_rate_permille,
    ))
}

/// The free threshold (Freigrenze, § 3 Abs. 3 SolZG) of `year` for `filing`, in whole euros.
///
/// Returns `None` for a year without a threshold in `rules/`. Below the threshold no surcharge is
/// due.
///
/// # Examples
///
/// ```
/// use fiskus::{solidarity_free_threshold_eur, FilingStatus, TaxYear};
///
/// let year = *TaxYear::ALL.last().unwrap();
/// let single = solidarity_free_threshold_eur(year, FilingStatus::Single).unwrap();
/// let joint = solidarity_free_threshold_eur(year, FilingStatus::Joint).unwrap();
/// assert!(joint >= single);
/// ```
#[must_use]
pub fn solidarity_free_threshold_eur(year: TaxYear, filing: FilingStatus) -> Option<i128> {
    let solidarity = params::solidarity_for(year)?;
    Some(match filing {
        FilingStatus::Single => solidarity.free_threshold_single_eur,
        FilingStatus::Joint => solidarity.free_threshold_joint_eur,
    })
}

/// The citation, source and archived copy of the year's solidarity threshold, or `None` for a year
/// without one.
///
/// # Examples
///
/// ```
/// use fiskus::{solidarity_source, TaxYear};
///
/// let year = *TaxYear::ALL.last().unwrap();
/// assert!(solidarity_source(year).is_some());
/// ```
#[must_use]
pub fn solidarity_source(year: TaxYear) -> Option<Source> {
    params::solidarity_for(year).map(|solidarity| Source::from(&solidarity.source))
}

/// The surcharge for an income tax above a threshold. Both rates are in permille of the tax, or of
/// the excess over the threshold in the mitigation zone.
fn surcharge_above(
    income_tax: Cents,
    free_threshold: Cents,
    full_rate_permille: i128,
    mitigation_rate_permille: i128,
) -> Cents {
    let tax = income_tax.get();
    let excess = tax.saturating_sub(free_threshold.get());
    let full = tax.saturating_mul(full_rate_permille) / PERMILLE;
    let mitigated = excess.saturating_mul(mitigation_rate_permille) / PERMILLE;
    Cents::new(full.min(mitigated).max(0))
}

const PERMILLE: i128 = 1000;

#[cfg(kani)]
mod verification {
    use super::*;

    const BOUND_CENTS: i128 = 1_000_000_000_000_000;
    // The full rate is 5.5 % (§ 4 SolZG). The mitigation rate is 20 % up to VZ 2020 and 11.9 % from
    // VZ 2021, so the rule files use these two pairs. Each proof uses concrete rates: a symbolic
    // rate times a symbolic tax makes the solver run for hours.
    const FULL_PERMILLE: i128 = 55;
    const MITIGATION_PERMILLE_UP_TO_2020: i128 = 200;
    const MITIGATION_PERMILLE_FROM_2021: i128 = 119;

    fn assume_bounded_inputs(tax: i128, threshold: i128) {
        kani::assume(tax >= -BOUND_CENTS && tax <= BOUND_CENTS);
        kani::assume(threshold >= -BOUND_CENTS && threshold <= BOUND_CENTS);
    }

    // The surcharge is never negative, never above the full rate of the tax, and zero at or below
    // the threshold, for both mitigation rates in the rule files.
    #[kani::proof]
    fn surcharge_is_bounded_by_the_full_rate_and_zero_below_the_threshold() {
        let tax: i128 = kani::any();
        let threshold: i128 = kani::any();
        assume_bounded_inputs(tax, threshold);

        for mitigation in [
            MITIGATION_PERMILLE_UP_TO_2020,
            MITIGATION_PERMILLE_FROM_2021,
        ] {
            let surcharge = surcharge_above(
                Cents::new(tax),
                Cents::new(threshold),
                FULL_PERMILLE,
                mitigation,
            )
            .get();
            assert!(surcharge >= 0);
            assert!(surcharge <= tax.max(0) * FULL_PERMILLE / PERMILLE);
            if tax <= threshold {
                assert_eq!(surcharge, 0);
            }
        }
    }

    // In the mitigation zone the surcharge is at most the mitigation rate of the excess over the
    // threshold, for both mitigation rates in the rule files.
    #[kani::proof]
    fn surcharge_is_capped_by_the_mitigation_rate() {
        let tax: i128 = kani::any();
        let threshold: i128 = kani::any();
        assume_bounded_inputs(tax, threshold);

        for mitigation in [
            MITIGATION_PERMILLE_UP_TO_2020,
            MITIGATION_PERMILLE_FROM_2021,
        ] {
            let surcharge = surcharge_above(
                Cents::new(tax),
                Cents::new(threshold),
                FULL_PERMILLE,
                mitigation,
            )
            .get();
            let excess = (tax - threshold).max(0);
            assert!(surcharge <= excess * mitigation / PERMILLE);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use proptest::prelude::*;

    // Sample threshold, rates and taxes for the fixtures. They are not statute values.
    const SAMPLE_THRESHOLD_CENTS: i128 = 1_000_000;
    const SAMPLE_FULL_PERMILLE: i128 = 55;
    const SAMPLE_MITIGATION_PERMILLE: i128 = 119;

    fn sample(tax: Cents, threshold: Cents) -> Cents {
        surcharge_above(
            tax,
            threshold,
            SAMPLE_FULL_PERMILLE,
            SAMPLE_MITIGATION_PERMILLE,
        )
    }

    #[test]
    fn zero_at_and_below_the_threshold() {
        let threshold = Cents::new(SAMPLE_THRESHOLD_CENTS);
        assert_eq!(sample(threshold, threshold), Cents::new(0));
        assert_eq!(sample(Cents::new(0), threshold), Cents::new(0));
    }

    #[test]
    fn full_rate_far_above_the_threshold() {
        let tax = Cents::new(SAMPLE_THRESHOLD_CENTS * 100);
        let threshold = Cents::new(SAMPLE_THRESHOLD_CENTS);
        assert_eq!(
            sample(tax, threshold),
            Cents::new(tax.get() * SAMPLE_FULL_PERMILLE / PERMILLE)
        );
    }

    #[test]
    fn mitigation_zone_caps_the_surcharge_just_above_the_threshold() {
        let threshold = Cents::new(SAMPLE_THRESHOLD_CENTS);
        let just_above = Cents::new(SAMPLE_THRESHOLD_CENTS + 100);
        assert_eq!(sample(just_above, threshold), Cents::new(11));
    }

    // In each year, the surcharge is the smaller of the full rate on the tax and the year's
    // mitigation rate on the excess over the threshold. A tax 1 000 € above the threshold is in the
    // mitigation zone, where the excess term is the smaller one.
    #[test]
    fn each_years_surcharge_is_the_smaller_of_its_two_rates() {
        for year in TaxYear::ALL {
            let Some(solidarity) = params::solidarity_for(year) else {
                continue;
            };
            let threshold = Cents::from_euros(solidarity.free_threshold_single_eur).get();
            let excess = 100_000;
            let tax = threshold + excess;
            let full = tax * solidarity.full_rate_permille / PERMILLE;
            let mitigated = excess * solidarity.mitigation_rate_permille / PERMILLE;
            let surcharge = solidarity_surcharge(year, FilingStatus::Single, Cents::new(tax))
                .expect("a year with a threshold has a surcharge");
            assert_eq!(surcharge.get(), full.min(mitigated), "{year:?}");
        }
    }

    #[test]
    fn rates_come_from_the_rules() {
        for year in TaxYear::ALL {
            let Some(solidarity) = params::solidarity_for(year) else {
                continue;
            };
            assert!(
                solidarity.full_rate_permille < solidarity.mitigation_rate_permille,
                "{year:?}"
            );
            assert!(solidarity.mitigation_rate_permille <= PERMILLE, "{year:?}");
        }
    }

    // The conformance point search (scripts/conformance/points.rs) finds the full-rate edge with 5.5 %, which
    // it cannot read from the rules. This test pins the rule to that constant, so a change fails here.
    #[test]
    fn full_rate_is_five_and_a_half_percent_in_every_year() {
        for year in TaxYear::ALL {
            if let Some(solidarity) = params::solidarity_for(year) {
                assert_eq!(solidarity.full_rate_permille, 55, "{year:?}");
            }
        }
    }

    #[test]
    fn overflow_saturates_instead_of_panicking() {
        assert!(sample(Cents::new(i128::MAX), Cents::new(0)).get() >= 0);
    }

    #[test]
    fn years_without_a_threshold_have_no_surcharge() {
        for year in TaxYear::ALL {
            let has_threshold = params::solidarity_for(year).is_some();
            let surcharge =
                solidarity_surcharge(year, FilingStatus::Single, Cents::from_euros(1_000_000));
            assert_eq!(surcharge.is_some(), has_threshold, "{year:?}");
        }
    }

    #[test]
    fn every_year_with_a_threshold_is_zero_at_it_for_both_filings() {
        for year in TaxYear::ALL {
            let Some(solidarity) = params::solidarity_for(year) else {
                continue;
            };
            let single = Cents::from_euros(solidarity.free_threshold_single_eur);
            let joint = Cents::from_euros(solidarity.free_threshold_joint_eur);
            assert_eq!(
                solidarity_surcharge(year, FilingStatus::Single, single),
                Some(Cents::new(0)),
                "{year:?}"
            );
            assert_eq!(
                solidarity_surcharge(year, FilingStatus::Joint, joint),
                Some(Cents::new(0)),
                "{year:?}"
            );
        }
    }

    #[test]
    fn joint_filers_use_the_joint_threshold() {
        for year in TaxYear::ALL {
            let Some(solidarity) = params::solidarity_for(year) else {
                continue;
            };
            let tax = Cents::from_euros(solidarity.free_threshold_single_eur);
            assert_eq!(
                solidarity_surcharge(year, FilingStatus::Joint, tax),
                Some(Cents::new(0)),
                "{year:?}"
            );
        }
    }

    proptest! {
        #[test]
        fn surcharge_never_decreases_as_tax_rises(a in 0..i128::MAX / 1000, b in 0..i128::MAX / 1000, threshold in 0..1_000_000_000i128) {
            let (low, high) = (a.min(b), a.max(b));
            let threshold = Cents::new(threshold);
            prop_assert!(sample(Cents::new(low), threshold) <= sample(Cents::new(high), threshold));
        }

        #[test]
        fn surcharge_is_never_negative(tax in any::<i128>(), threshold in any::<i128>()) {
            prop_assert!(sample(Cents::new(tax), Cents::new(threshold)).get() >= 0);
        }

        #[test]
        fn surcharge_of_a_listed_year_is_never_negative(index in 0..TaxYear::ALL.len(), tax in any::<i128>(), joint in any::<bool>()) {
            let filing = if joint { FilingStatus::Joint } else { FilingStatus::Single };
            if let Some(surcharge) = solidarity_surcharge(TaxYear::ALL[index], filing, Cents::new(tax)) {
                prop_assert!(surcharge.get() >= 0);
            }
        }
    }
}
