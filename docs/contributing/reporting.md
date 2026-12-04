# Reporting a problem

You do not need to write code to help fiskus. A wrong figure, a page that disagrees with the statute, or a rule that is missing is a useful report. Use the GitHub issue form that matches your report. Each form asks for what the maintainers need to check it.

| Report | Form | Use it for |
|---|---|---|
| Wrong figure | [Wrong figure](https://github.com/kondominium/fiskus/issues/new?template=wrong-figure.yml) | A figure from fiskus differs from the statute or from the BMF calculator |
| Inconsistency | [Inconsistency](https://github.com/kondominium/fiskus/issues/new?template=inconsistency.yml) | Two pages disagree, a link is broken, or a citation is wrong |
| Tax rule request | [Tax rule request](https://github.com/kondominium/fiskus/issues/new?template=tax-rule.yml) | A statute section, a year or a rule that fiskus does not cover yet |

## Security problems

Do not open a public issue for a vulnerability, or for anything that could cause harm. Email **security@kondominium.app** instead. The [security policy](https://github.com/kondominium/fiskus/blob/main/SECURITY.md) describes what to include.

## Before you report a figure

A figure is only wrong against a source you can name. Gather these before you open the form:

- **The input.** The tax year, the filing status, and the taxable income in euros (zu versteuerndes Einkommen). Use an invented income if the real one identifies you.
- **The fiskus figure.** The number that fiskus returns, from `assess` or the surcharge.
- **The expected figure and its source.** A result of the [BMF income tax calculator](https://www.bmf-steuerrechner.de/ekst/eingabeformekst.xhtml) with the fields you entered, or the statute section that sets the rule.

A figure that differs from the calculator is a report even when you cannot name the statute. The calculator is the check that fiskus is held to. The statute is what the calculator follows.

## Writing the report

- Use the exact figures. Quote the text of a page when the report is about wording.
- One problem per issue. A wrong figure in two years is two issues, or one issue with a table of inputs and results.
- Search the open issues first. Add your case to an existing issue when it is the same problem.

## What happens next

A maintainer checks the report against the source, and labels it. A confirmed figure becomes a test before the fix. A rule request is checked against the roadmap, which lists what fiskus plans to cover and in which order.

fiskus is not tax advice, and it is not official software of the Federal Ministry of Finance (Bundesministerium der Finanzen, BMF) or ELSTER. A report does not change your tax return. Check your own figures with a tax adviser when it matters.
