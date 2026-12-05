# Solidarity surcharge (Solidaritätszuschlag), SolZG

The solidarity surcharge is a charge on the income tax. It is zero up to a free threshold, and above it the surcharge rises with a mitigation cap. The statute is the Solidarity Surcharge Act (Solidaritätszuschlaggesetz 1995, SolZG).

## Rule

Let `S` be the income tax of the filing unit in cents, and `F` the free threshold of the year and filing status, from § 3 Abs. 3 SolZG. Let `f` be the full rate, 5.5 %, and `m` the mitigation rate of the year. The surcharge is

$$
\text{surcharge}(S, F) = \min\!\left(\left\lfloor f\,S \right\rfloor,\; \left\lfloor m\,(S - F) \right\rfloor\right), \qquad \text{and } 0 \text{ for } S \le F
$$

The first term is 5.5 % of the income tax (§ 4 SolZG). The second term is the mitigation cap, `m` of the amount above the threshold (§ 4 SolZG). The mitigation rate `m` is 20 % for the years up to VZ 2020 and 11.9 % from VZ 2021. The surcharge is never negative. Fractions of a cent are dropped.

`assess` computes the surcharge on the income tax it has just worked out, and returns it as `Assessment.solidarity_surcharge`. `solidarity_surcharge` is the same calculation for an income tax amount passed in directly.

The threshold is per year and per filing status. The joint threshold applies to joint filing (§ 3 Abs. 3 Satz 1 Nr. 1 SolZG, for the cases of § 32a Abs. 5 and 6 EStG), and the single one to every other case (Nr. 2).

## Years

The thresholds and both rates are in `data/rules/<year>.toml` under `[solidarity]`, with the citation that sets them.

- **VZ 2004 and VZ 2006 to 2023:** the threshold is the `SOLZFREI` figure of the BMF payroll tables (Programmablaufplan, PAP) of the year, with the joint figure set by `KZTAB` (twice the single figure). The mitigation rate is the `SOLZMIN` formula of the same table. The statute text of these years is not archived, so the citations name the PAP and say so.
- **VZ 2005:** the same threshold and mitigation rate, confirmed by the BMF calculator. Its PAP is not archived, so the citation names the calculator instead.
- **VZ 2024 to 2026:** the thresholds are set by the Tax Development Act (Steuerfortentwicklungsgesetz, BGBl. 2024 I Nr. 449), and the statute text is archived.
- **VZ 2003:** no `[solidarity]` table, because neither the statute nor the PAP for this year is archived, and the BMF calculator returns no figure for it. `solidarity_surcharge` returns `None` for it.

## What the tests check

- The surcharge is zero at and below the threshold, for both filings, in every year that has one.
- It never decreases as the income tax rises, and it is never negative.
- The mitigation cap holds for every year: the surcharge is the smaller of the full rate on the tax and the year's mitigation rate on the excess.
- A year without a threshold gives `None`.
- The Kani proofs hold for every pair of rates with `0 < full < mitigation <= 100 %`.

The rates and the thresholds are read from the rule files. The build checks that the full rate is below the mitigation rate, and that the mitigation rate is at most 100 %. The surcharge is checked against the BMF calculator for VZ 2004 to 2026. VZ 2003 has no calculator figure.

## Not yet in fiskus

- The surcharge for VZ 2003, until its statute or PAP is archived.
- Child allowances in the basis of the surcharge. The surcharge here is on the income tax alone.
</content>
