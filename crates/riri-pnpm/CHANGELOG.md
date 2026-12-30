# Changelog

## [0.3.1](https://github.com/smarlhens/riri-node-tools/compare/riri-pnpm-v0.3.0...riri-pnpm-v0.3.1) (2026-12-30)


### Features

* support pnpm lockfile v13 ([4df123b](https://github.com/smarlhens/riri-node-tools/commit/4df123b92c054708f63f2a2236194c596f2097cd))


### Bug Fixes

* follow npm aliases in deprecation reports of pnpm projects ([680a421](https://github.com/smarlhens/riri-node-tools/commit/680a421e8ba7729c605186862e630a6031a606c5))
* read the dependencies of pnpm v5 & v6 lockfiles without workspace ([1c1f848](https://github.com/smarlhens/riri-node-tools/commit/1c1f848264ad0aecca3d716ef62bc699ea1d2cd5))
* read the range of catalog dependencies in deprecation reports ([b7bc709](https://github.com/smarlhens/riri-node-tools/commit/b7bc7092752bf9dcd949e30c11e89e0c4d665074))
* scope pins & deprecation reports to each workspace project ([29a5a4f](https://github.com/smarlhens/riri-node-tools/commit/29a5a4ffbf0f712e568d1622aab2b81501b078c3))


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * riri-common bumped from 0.3.0 to 0.3.1

## [0.3.0](https://github.com/smarlhens/riri-node-tools/compare/riri-pnpm-v0.2.1...riri-pnpm-v0.3.0) (2026-11-08)


### ⚠ BREAKING CHANGES

* **pnpm:** resolve named catalogs from the lockfile

### Features

* **pnpm:** resolve named catalogs from the lockfile ([1e8408a](https://github.com/smarlhens/riri-node-tools/commit/1e8408a13aae209f1acb8dcf187a54f25463c5e6))


### Bug Fixes

* **npd:** pin registry versions, ranges & tags only ([bece621](https://github.com/smarlhens/riri-node-tools/commit/bece62113c6f2f68d4f8f3b24927ff3a88c29609))
* **pnpm:** parse blank catalog keys as empty ([95f230f](https://github.com/smarlhens/riri-node-tools/commit/95f230fa03b157797c186bcb3b140f5ff1c46e0a))


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * riri-common bumped from 0.2.1 to 0.3.0

## [0.2.1](https://github.com/smarlhens/riri-node-tools/compare/riri-pnpm-v0.2.0...riri-pnpm-v0.2.1) (2026-11-02)


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * riri-common bumped from 0.2.0 to 0.2.1
    * riri-find-up bumped from 0.1.2 to 0.1.3

## [0.2.0](https://github.com/smarlhens/riri-node-tools/compare/riri-pnpm-v0.1.4...riri-pnpm-v0.2.0) (2026-08-19)


### ⚠ BREAKING CHANGES

* yield bare package names from engines_iter

### Features

* yield bare package names from engines_iter ([5c58d30](https://github.com/smarlhens/riri-node-tools/commit/5c58d30ff40bc989a57e877e7c09756f1b5d5a76))


### Documentation

* state the public api policy & publish metadata ([85a0e33](https://github.com/smarlhens/riri-node-tools/commit/85a0e3351be424bdc062e93323bdd39577cc871f))


### Chores

* add description to every publishable crate ([4348806](https://github.com/smarlhens/riri-node-tools/commit/4348806dceb058887c016e3eeeefed58280f2a6b))
* declare rust-version 1.88.0 across the workspace ([fa09fc8](https://github.com/smarlhens/riri-node-tools/commit/fa09fc86413fb202faf48df8364ca30ed87aa396))


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * riri-common bumped from 0.1.4 to 0.2.0
    * riri-find-up bumped from 0.1.1 to 0.1.2

## [0.1.4](https://github.com/smarlhens/riri-node-tools/compare/riri-pnpm-v0.1.3...riri-pnpm-v0.1.4) (2026-07-21)


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * riri-common bumped from 0.1.3 to 0.1.4

## [0.1.3](https://github.com/smarlhens/riri-node-tools/compare/riri-pnpm-v0.1.2...riri-pnpm-v0.1.3) (2026-06-23)


### Features

* **ncd:** add npm-check-deprecations tool ([454d943](https://github.com/smarlhens/riri-node-tools/commit/454d94350be8408b2b82e5e0e842772620a19932))


### Code Refactoring

* **pnpm:** gate catalog module behind catalog feature ([9b94a46](https://github.com/smarlhens/riri-node-tools/commit/9b94a464f056abaaa21d56ad972a4fc3862df14b))


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * riri-common bumped from 0.1.2 to 0.1.3

## [0.1.2](https://github.com/smarlhens/riri-node-tools/compare/riri-pnpm-v0.1.1...riri-pnpm-v0.1.2) (2026-06-09)


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * riri-common bumped from 0.1.1 to 0.1.2

## [0.1.1](https://github.com/smarlhens/riri-node-tools/compare/riri-pnpm-v0.1.0...riri-pnpm-v0.1.1) (2026-05-28)


### Features

* **npd:** pnpm catalog support ([1d13d90](https://github.com/smarlhens/riri-node-tools/commit/1d13d904b8b8cf36baff810b247524c005b180d9))
* **npd:** pnpm resolver via importers + use fake names in fixtures ([f582097](https://github.com/smarlhens/riri-node-tools/commit/f582097facfebd4ba8b9b142e0b8b352462316ec))
* **riri-pnpm:** add v6 format support (pnpm v8) ([55ec43d](https://github.com/smarlhens/riri-node-tools/commit/55ec43d4db1a14525e991802c57839fab868daba))
* **riri-pnpm:** add v9 format support (pnpm v9/v10) ([218e812](https://github.com/smarlhens/riri-node-tools/commit/218e81218c8a9508e3b3642581acbcdd71a527c6))
* **riri-pnpm:** handle v11 multi-document YAML ([32d0d42](https://github.com/smarlhens/riri-node-tools/commit/32d0d42cada1eb58fa70491bd9eedae360860f00))
* **riri-pnpm:** implement v5 format parser & LockfileEngines ([3432c35](https://github.com/smarlhens/riri-node-tools/commit/3432c356690982c5ed8f3d63905da6e05e5f54ff))
* workspace / monorepo support ([64d33c1](https://github.com/smarlhens/riri-node-tools/commit/64d33c1dc692d39edd2017a48540df84224b023a))


### Code Refactoring

* **riri-pnpm:** migrate from serde_yml to serde-saphyr ([a912ef5](https://github.com/smarlhens/riri-node-tools/commit/a912ef52adce7e4970709b6c3c0592befee705a9))


### Tests

* replace real package names with fake names in pnpm fixtures ([683fb34](https://github.com/smarlhens/riri-node-tools/commit/683fb34130a80be84cdf990265377b11bad22aa3))
* **riri-pnpm:** add v7, v8 & v10 format fixtures ([51db74b](https://github.com/smarlhens/riri-node-tools/commit/51db74b06c86f160519a21d6b7f36b296a6f71ce))
* **riri-pnpm:** cross-parity computation fixtures ([c82be68](https://github.com/smarlhens/riri-node-tools/commit/c82be68228f8d157cc2e8c4b0c6e85a0a6a9bf66))
* **riri-pnpm:** parse error & edge case unit tests ([7b84204](https://github.com/smarlhens/riri-node-tools/commit/7b8420474f4ac4134cbe4265dc5199dd74c97772))
* **riri-pnpm:** v5 fixture & parse snapshot test ([5e02d92](https://github.com/smarlhens/riri-node-tools/commit/5e02d9290ae578604aaa6b829608fad62853d198))


### Continuous Integration

* **release-please:** fix unbumpable workspace.deps baseline ([91130bc](https://github.com/smarlhens/riri-node-tools/commit/91130bc6a37eda575a0f1f6997d1e2f86704e251))
* **release-please:** inline internal deps for plugin changelog rendering ([e9e68e9](https://github.com/smarlhens/riri-node-tools/commit/e9e68e97b9a712676bf31a7f2965e1b3f7909b37))
* **release-please:** wire cargo-workspace plugin for in-graph crates ([32c754c](https://github.com/smarlhens/riri-node-tools/commit/32c754ce56369a03e2f6c0940f54fa81af4d5458))


### Chores

* **deps:** bump cargo dependencies ([441696f](https://github.com/smarlhens/riri-node-tools/commit/441696f1f8356397d1c447194f013f7697577bfe))
* **deps:** bump serde-saphyr to 0.0.26 ([d1d0b0c](https://github.com/smarlhens/riri-node-tools/commit/d1d0b0c99914a7985bba367d4fc42bd8f77a9e5c))
* **riri-pnpm:** add serde, serde_yml & thiserror deps ([82c7c86](https://github.com/smarlhens/riri-node-tools/commit/82c7c86f10fdcf022aec07bf5d0f1f5e738f1cad))
* scaffold cargo workspace ([d277472](https://github.com/smarlhens/riri-node-tools/commit/d277472ded24531798692beed5dff2e5d114621f))
* update rust crates ([38c586d](https://github.com/smarlhens/riri-node-tools/commit/38c586d4a78b10d66591d2343bf833220e76ea6c))


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * riri-common bumped from 0.1.0 to 0.1.1
    * riri-find-up bumped from 0.1.0 to 0.1.1
