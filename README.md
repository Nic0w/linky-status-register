# Linky Status Register

This crate provides a parser for the Linky status register, which is a 32-bit register that contains various status flags and values.

The code was heavily written using Antigravity, with some manual adjustments here and there.

## Library
- the source of the information is the Linky "TIC" (Télé-Information Client) datasheet (see [Enedis-MOP-CPT_002E.pdf](./Enedis-MOP-CPT_002E.pdf)) which is available on Enedis website
- Gemini was used to transcribe Section 6.2.3.14 of the datasheet (which is a big table that describes the status register) to plain text: [STATUS_REGISTER.md](./STATUS_REGISTER.md)
- Gemini was used to generate the Rust structs from the plain text description: [src/model.rs](./linky-status-register/src/model.rs)
- Gemini was used to generate unit tests. Some known values of the status register were used to generate functional tests: [functional_tests.rs](./linky-status-register/src/functional_tests.rs)

## CLI
- Gemini was used to generate binary linky-cli (see usage section)

## Home Assistant
- Once the Rust code was proven functional, Gemini was asked to generate a Home Assistant port of the parsing, as a template sensor: [linky_ha_template.yaml](./linky_ha_template.yaml)
- Gemini was provided with live template output for known values of the status register, to test against linky-cli output. Some bugs were found and fixed (bad bitwise operations in the Jinja templates)

## Python
[register.py](./register.py) was an early attempt at doing direct datasheet to code generation using Gemini 3.0 (it works).

## Usage (as a library)

```rust
use linky_status_register::LinkyStatus;

let status = LinkyStatus::from_str("423ACC01").unwrap();
```

## Usage (as a CLI)

`linky-cli` is a binary that can be used to parse the Linky status register. It takes one or two arguments (hexadecimal strings). When used with one argument, it prints the description of the status register. When used with two arguments, it prints the difference between the two status registers.

```bash
$ linky-cli 013A8000
Description du registre d'état Linky
Contact Sec                   : Fermé
Organe de coupure             : Fermé
Cache Borne Distributeur      : Fermé
Surtension                    : Non
Dépassement Puissance         : Non
Mode de Fonctionnement        : Consommateur
Sens Energie Active           : Positive
Tarif Fournisseur             : Index 1
Tarif Distributeur            : Index 3
Horloge Dégradée              : Non
Mode Télé-info                : Standard
État Euridis                  : Activé (Sécurisé)
État CPL                      : Nouveau/Verrouillé
Synchro CPL                   : Non
Couleur Tempo (Jour)          : Bleu
Couleur Tempo (Demain)        : Pas d'annonce
Préavis Pointe Mobile         : Aucun
```

```bash
$ linky-cli 013A8000 013A8001
Comparaison: 013A8000 -> 013A8001
Contact Sec                   : Fermé -> Ouvert
```

## Usage (as a Home Assistant template sensor)

The yaml file [linky_ha_template.yaml](./linky_ha_template.yaml) can be used as a template sensor for Home Assistant.
It can be included in `configuration.yaml` as a [package](https://www.home-assistant.io/docs/configuration/packages/).
