# Changelog

## [0.2.3](https://github.com/smarlhens/riri-node-tools/compare/riri-ncd-v0.2.2...riri-ncd-v0.2.3) (2026-12-30)


### Features

* support pnpm lockfile v13 ([4df123b](https://github.com/smarlhens/riri-node-tools/commit/4df123b92c054708f63f2a2236194c596f2097cd))


### Bug Fixes

* follow npm aliases in deprecation reports of pnpm projects ([680a421](https://github.com/smarlhens/riri-node-tools/commit/680a421e8ba7729c605186862e630a6031a606c5))
* read registry responses over 10 mb ([b5bb8ae](https://github.com/smarlhens/riri-node-tools/commit/b5bb8ae075f6e0fbe3cb14aa25b0742ba3bbdbed))
* scope pins & deprecation reports to each workspace project ([29a5a4f](https://github.com/smarlhens/riri-node-tools/commit/29a5a4ffbf0f712e568d1622aab2b81501b078c3))


### Performance Improvements

* share packuments between workspace members ([7fc393d](https://github.com/smarlhens/riri-node-tools/commit/7fc393d5cdb7c4026e5750a3e45221eaca5b710f))


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * riri-common bumped from 0.3.0 to 0.3.1
    * riri-lockfile bumped from 0.1.3 to 0.1.4
    * riri-npm bumped from 0.2.2 to 0.2.3
    * riri-pnpm bumped from 0.3.0 to 0.3.1
    * riri-semver-range bumped from 0.1.4 to 0.1.5
    * riri-workspace bumped from 0.1.7 to 0.1.8
    * riri-yarn bumped from 0.1.7 to 0.1.8

## [0.2.2](https://github.com/smarlhens/riri-node-tools/compare/riri-ncd-v0.2.1...riri-ncd-v0.2.2) (2026-11-08)


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * riri-common bumped from 0.2.1 to 0.3.0
    * riri-lockfile bumped from 0.1.2 to 0.1.3
    * riri-npm bumped from 0.2.1 to 0.2.2
    * riri-pnpm bumped from 0.2.1 to 0.3.0
    * riri-workspace bumped from 0.1.6 to 0.1.7
    * riri-yarn bumped from 0.1.6 to 0.1.7

## [0.2.1](https://github.com/smarlhens/riri-node-tools/compare/riri-ncd-v0.2.0...riri-ncd-v0.2.1) (2026-11-02)


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * riri-common bumped from 0.2.0 to 0.2.1
    * riri-lockfile bumped from 0.1.1 to 0.1.2
    * riri-npm bumped from 0.2.0 to 0.2.1
    * riri-pnpm bumped from 0.2.0 to 0.2.1
    * riri-semver-range bumped from 0.1.3 to 0.1.4
    * riri-workspace bumped from 0.1.5 to 0.1.6
    * riri-yarn bumped from 0.1.5 to 0.1.6

## [0.2.0](https://github.com/smarlhens/riri-node-tools/compare/riri-ncd-v0.1.2...riri-ncd-v0.2.0) (2026-08-19)


### ⚠ BREAKING CHANGES

* **ncd:** make the http client opt-in

### Features

* **ncd:** add a file-backed deprecation source ([f55bb89](https://github.com/smarlhens/riri-node-tools/commit/f55bb8962c9713a99820041be5aa42a4091c50b9))
* **ncd:** make the http client opt-in ([698fce8](https://github.com/smarlhens/riri-node-tools/commit/698fce8f3428ff7d6b39dbbad5689637d302b709))
* **nce,npd,ncd:** feature-gate the cli module ([7ab07ca](https://github.com/smarlhens/riri-node-tools/commit/7ab07ca085db59a19e14d4c5bfcd127b6780d82a))
* **nce,npd,ncd:** re-export consumer-facing types ([7e5160c](https://github.com/smarlhens/riri-node-tools/commit/7e5160c4a952e839f94bdb7e8ea165791d3da083))
* **nce,npd:** add lockfile-agnostic parse entry point ([c9a1ce3](https://github.com/smarlhens/riri-node-tools/commit/c9a1ce3dac9b47471981f84d188ef1394efad23c))


### Chores

* add description to every publishable crate ([4348806](https://github.com/smarlhens/riri-node-tools/commit/4348806dceb058887c016e3eeeefed58280f2a6b))
* declare rust-version 1.88.0 across the workspace ([fa09fc8](https://github.com/smarlhens/riri-node-tools/commit/fa09fc86413fb202faf48df8364ca30ed87aa396))


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * riri-common bumped from 0.1.4 to 0.2.0
    * riri-lockfile bumped from 0.1.0 to 0.1.1
    * riri-npm bumped from 0.1.4 to 0.2.0
    * riri-pnpm bumped from 0.1.4 to 0.2.0
    * riri-semver-range bumped from 0.1.2 to 0.1.3
    * riri-task-runner bumped from 0.1.2 to 0.1.3
    * riri-workspace bumped from 0.1.4 to 0.1.5
    * riri-yarn bumped from 0.1.4 to 0.1.5

## [0.1.2](https://github.com/smarlhens/riri-node-tools/compare/riri-ncd-v0.1.1...riri-ncd-v0.1.2) (2026-07-21)


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * riri-common bumped from 0.1.3 to 0.1.4
    * riri-npm bumped from 0.1.3 to 0.1.4
    * riri-pnpm bumped from 0.1.3 to 0.1.4
    * riri-task-runner bumped from 0.1.1 to 0.1.2
    * riri-workspace bumped from 0.1.3 to 0.1.4
    * riri-yarn bumped from 0.1.3 to 0.1.4

## [0.1.1](https://github.com/smarlhens/riri-node-tools/compare/riri-ncd-v0.1.0...riri-ncd-v0.1.1) (2026-06-23)


### Features

* **ncd:** add npm-check-deprecations tool ([454d943](https://github.com/smarlhens/riri-node-tools/commit/454d94350be8408b2b82e5e0e842772620a19932))


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * riri-common bumped from 0.1.2 to 0.1.3
    * riri-npm bumped from 0.1.2 to 0.1.3
    * riri-pnpm bumped from 0.1.2 to 0.1.3
    * riri-semver-range bumped from 0.1.1 to 0.1.2
    * riri-task-runner bumped from 0.1.0 to 0.1.1
    * riri-workspace bumped from 0.1.2 to 0.1.3
    * riri-yarn bumped from 0.1.2 to 0.1.3
