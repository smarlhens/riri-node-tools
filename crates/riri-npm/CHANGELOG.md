# Changelog

## [0.2.3](https://github.com/smarlhens/riri-node-tools/compare/riri-npm-v0.2.2...riri-npm-v0.2.3) (2026-12-30)


### Bug Fixes

* scope pins & deprecation reports to each workspace project ([29a5a4f](https://github.com/smarlhens/riri-node-tools/commit/29a5a4ffbf0f712e568d1622aab2b81501b078c3))


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * riri-common bumped from 0.3.0 to 0.3.1

## [0.2.2](https://github.com/smarlhens/riri-node-tools/compare/riri-npm-v0.2.1...riri-npm-v0.2.2) (2026-11-08)


### Bug Fixes

* **npd:** pin registry versions, ranges & tags only ([bece621](https://github.com/smarlhens/riri-node-tools/commit/bece62113c6f2f68d4f8f3b24927ff3a88c29609))


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * riri-common bumped from 0.2.1 to 0.3.0

## [0.2.1](https://github.com/smarlhens/riri-node-tools/compare/riri-npm-v0.2.0...riri-npm-v0.2.1) (2026-11-02)


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * riri-common bumped from 0.2.0 to 0.2.1

## [0.2.0](https://github.com/smarlhens/riri-node-tools/compare/riri-npm-v0.1.4...riri-npm-v0.2.0) (2026-08-19)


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

## [0.1.4](https://github.com/smarlhens/riri-node-tools/compare/riri-npm-v0.1.3...riri-npm-v0.1.4) (2026-07-21)


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * riri-common bumped from 0.1.3 to 0.1.4

## [0.1.3](https://github.com/smarlhens/riri-node-tools/compare/riri-npm-v0.1.2...riri-npm-v0.1.3) (2026-06-23)


### Features

* **ncd:** add npm-check-deprecations tool ([454d943](https://github.com/smarlhens/riri-node-tools/commit/454d94350be8408b2b82e5e0e842772620a19932))


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * riri-common bumped from 0.1.2 to 0.1.3

## [0.1.2](https://github.com/smarlhens/riri-node-tools/compare/riri-npm-v0.1.1...riri-npm-v0.1.2) (2026-06-09)


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * riri-common bumped from 0.1.1 to 0.1.2

## [0.1.1](https://github.com/smarlhens/riri-node-tools/compare/riri-npm-v0.1.0...riri-npm-v0.1.1) (2026-05-28)


### Features

* **npd:** rewrite riri-npd to consume shared crates with npm support ([4291780](https://github.com/smarlhens/riri-node-tools/commit/42917808e53eb319387a2c759df7a5985d686db2))
* **riri-npm:** add version, resolved & link fields to NpmLockEntry ([d6d1e4d](https://github.com/smarlhens/riri-node-tools/commit/d6d1e4d348c591914bf1c778205d8c881090c7b2))
* **riri-npm:** impl LockfileEngines for NpmPackageLock ([0d5a75c](https://github.com/smarlhens/riri-node-tools/commit/0d5a75c057198e861452fe7aa6bb0f8e91ff8313))
* **riri-npm:** implement npm package-lock.json parsing (v1/v2/v3) ([2665b8f](https://github.com/smarlhens/riri-node-tools/commit/2665b8f08488446223101d4cf66fcc5834249cb8))
* **riri-types:** define LockfileEngines trait, Engines enum & EngineConstraintKey ([4e22602](https://github.com/smarlhens/riri-node-tools/commit/4e22602d95f0ef982f2a82dadece1411c85f0f7f))


### Code Refactoring

* extract parsers into riri-npm ([cc2df45](https://github.com/smarlhens/riri-node-tools/commit/cc2df456b74c2b206343a122b5019b092aa5bc96))
* rename riri-types to riri-common ([d42c2f0](https://github.com/smarlhens/riri-node-tools/commit/d42c2f0728fdf6b39b39db962a38d39bb6c0c943))


### Tests

* **riri-npm:** fixture parsing, snapshot tests & validation errors ([3df3d02](https://github.com/smarlhens/riri-node-tools/commit/3df3d025c2a088d0e149e94084bbe8abf8931e39))


### Continuous Integration

* **release-please:** fix unbumpable workspace.deps baseline ([91130bc](https://github.com/smarlhens/riri-node-tools/commit/91130bc6a37eda575a0f1f6997d1e2f86704e251))
* **release-please:** inline internal deps for plugin changelog rendering ([e9e68e9](https://github.com/smarlhens/riri-node-tools/commit/e9e68e97b9a712676bf31a7f2965e1b3f7909b37))
* **release-please:** wire cargo-workspace plugin for in-graph crates ([32c754c](https://github.com/smarlhens/riri-node-tools/commit/32c754ce56369a03e2f6c0940f54fa81af4d5458))


### Chores

* scaffold cargo workspace ([d277472](https://github.com/smarlhens/riri-node-tools/commit/d277472ded24531798692beed5dff2e5d114621f))


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * riri-common bumped from 0.1.0 to 0.1.1
