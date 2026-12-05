<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/kondominium/fiskus/main/docs/logos/fiskus-dark-mode.svg">
    <img src="https://raw.githubusercontent.com/kondominium/fiskus/main/docs/logos/fiskus-light-mode.svg" alt="fiskus" width="320">
  </picture>
</p>

<p align="center">
  Auditable German Income Tax Calculation (EStG § 32a) in Rust.
</p>

<p align="center">
  <a href="https://crates.io/crates/fiskus/0.1.0-beta2"><img src="https://img.shields.io/badge/crates.io-v0.1.0--beta2-orange" alt="crates.io"></a>
  <a href="https://docs.rs/fiskus"><img src="https://docs.rs/fiskus/badge.svg" alt="docs.rs"></a>
  <a href="https://github.com/kondominium/fiskus/blob/main/LICENSE"><img src="https://img.shields.io/crates/l/fiskus.svg" alt="license"></a>
</p>

<p align="center">
Not official software of the Federal Ministry of Finance (BMF) or ELSTER. Not tax advice.
</p>

<p align="center">
40M+ tax calculations per second on 1 thread under 60 MB peak RSS. (Apple M2 Pro)
</p>

## Getting Started

`fiskus` is a Rust crate. See [Using fiskus](https://fiskus.kondominium.app/usage/) for the API and a quick start.

## Documentation

- [How are taxes calculated?](https://fiskus.kondominium.app/guides/how-income-taxes-are-calculated-in-germany?utm_source=github): how the tax is worked out, step by step.
- [Using fiskus](https://fiskus.kondominium.app/usage?utm_source=github): calling the crate from Rust.
- [Formulas](https://fiskus.kondominium.app/formulas/grundfreibetrag?utm_source=github): formulas and boundaries, with citations.
- [Internal](https://fiskus.kondominium.app/internal/build?utm_source=github): build, testing, benchmarks.

## Contributing

Contributions are welcome. Start with [Contributing](https://fiskus.kondominium.app/contributing?utm_source=github).

## License

AGPL-3.0-only. A commercial license is available on request: contact@kondominium.app
