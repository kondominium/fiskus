// Disclaimer: independent reference engine, not official BMF or ELSTER software, not tax advice.
// Haftungsausschluss: unabhängige Referenzimplementierung, keine offizielle Software des BMF oder von ELSTER, keine Steuerberatung.
use crate::Cents;

/// Result of assessing one filing unit for a tax year: the tax to pay and the rates on it.
#[derive(Debug, Clone, PartialEq)]
pub struct Assessment {
    /// Taxable income (zu versteuerndes Einkommen), rounded down to whole euros, in cents.
    pub taxable_income: Cents,
    /// Income tax (tarifliche Einkommensteuer), in cents. Always a whole number of euros.
    pub income_tax: Cents,
    /// Average tax rate (Durchschnittssteuersatz): income tax divided by taxable income. A ratio of
    /// one, not money, so it is an `f64`. `0.0` for zero income.
    pub average_rate: f64,
    /// Marginal tax rate (Grenzsteuersatz): the tax on the next euro of taxable income. A ratio of
    /// one, not money, so it is an `f64`. `0.0` in the zero zone.
    pub marginal_rate: f64,
    /// Number of the zone that applies (§ 32a Abs. 1 EStG), `None` in the zero zone.
    pub zone_number: Option<u8>,
    /// Solidarity surcharge (Solidaritätszuschlag, § 4 SolZG) on the income tax, in cents. `None` for a
    /// year without a surcharge in fiskus. Zero when the tax is at or below the free threshold.
    pub solidarity_surcharge: Option<Cents>,
}
