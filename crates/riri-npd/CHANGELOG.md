# Changelog

## [0.2.1](https://github.com/smarlhens/riri-node-tools/compare/riri-npd-v0.2.0...riri-npd-v0.2.1) (2026-12-30)


### Features

* support pnpm lockfile v13 ([4df123b](https://github.com/smarlhens/riri-node-tools/commit/4df123b92c054708f63f2a2236194c596f2097cd))


### Bug Fixes

* check the root package of pnpm workspaces ([b14e6e2](https://github.com/smarlhens/riri-node-tools/commit/b14e6e29232394156628a0e5e69838bbeaaa326f))
* scope pins & deprecation reports to each workspace project ([29a5a4f](https://github.com/smarlhens/riri-node-tools/commit/29a5a4ffbf0f712e568d1622aab2b81501b078c3))


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * riri-common bumped from 0.3.0 to 0.3.1
    * riri-lockfile bumped from 0.1.3 to 0.1.4
    * riri-npm bumped from 0.2.2 to 0.2.3
    * riri-pnpm bumped from 0.3.0 to 0.3.1
    * riri-workspace bumped from 0.1.7 to 0.1.8
    * riri-yarn bumped from 0.1.7 to 0.1.8

## [0.2.0](https://github.com/smarlhens/riri-node-tools/compare/riri-npd-v0.1.6...riri-npd-v0.2.0) (2026-11-08)


### ⚠ BREAKING CHANGES

* **pnpm:** resolve named catalogs from the lockfile

### Features

* **pnpm:** resolve named catalogs from the lockfile ([1e8408a](https://github.com/smarlhens/riri-node-tools/commit/1e8408a13aae209f1acb8dcf187a54f25463c5e6))


### Bug Fixes

* **npd:** pin registry versions, ranges & tags only ([bece621](https://github.com/smarlhens/riri-node-tools/commit/bece62113c6f2f68d4f8f3b24927ff3a88c29609))


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * riri-common bumped from 0.2.1 to 0.3.0
    * riri-lockfile bumped from 0.1.2 to 0.1.3
    * riri-npm bumped from 0.2.1 to 0.2.2
    * riri-pnpm bumped from 0.2.1 to 0.3.0
    * riri-workspace bumped from 0.1.6 to 0.1.7
    * riri-yarn bumped from 0.1.6 to 0.1.7

## [0.1.6](https://github.com/smarlhens/riri-node-tools/compare/riri-npd-v0.1.5...riri-npd-v0.1.6) (2026-11-02)


### Tests

* use assert_eq for empty checks per clippy assert_is_empty ([f91f66d](https://github.com/smarlhens/riri-node-tools/commit/f91f66d56483a1a375d182407fc2649502d1dec8))


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * riri-common bumped from 0.2.0 to 0.2.1
    * riri-lockfile bumped from 0.1.1 to 0.1.2
    * riri-npm bumped from 0.2.0 to 0.2.1
    * riri-pnpm bumped from 0.2.0 to 0.2.1
    * riri-workspace bumped from 0.1.5 to 0.1.6
    * riri-yarn bumped from 0.1.5 to 0.1.6

## [0.1.5](https://github.com/smarlhens/riri-node-tools/compare/riri-npd-v0.1.4...riri-npd-v0.1.5) (2026-08-19)


### Features

* **nce,npd,ncd:** feature-gate the cli module ([7ab07ca](https://github.com/smarlhens/riri-node-tools/commit/7ab07ca085db59a19e14d4c5bfcd127b6780d82a))
* **nce,npd,ncd:** re-export consumer-facing types ([7e5160c](https://github.com/smarlhens/riri-node-tools/commit/7e5160c4a952e839f94bdb7e8ea165791d3da083))
* **nce,npd:** add lockfile-agnostic parse entry point ([c9a1ce3](https://github.com/smarlhens/riri-node-tools/commit/c9a1ce3dac9b47471981f84d188ef1394efad23c))


### Chores

* add description to every publishable crate ([4348806](https://github.com/smarlhens/riri-node-tools/commit/4348806dceb058887c016e3eeeefed58280f2a6b))
* declare rust-version 1.88.0 across the workspace ([fa09fc8](https://github.com/smarlhens/riri-node-tools/commit/fa09fc86413fb202faf48df8364ca30ed87aa396))
* **deps:** bump comfy-table to 8.0.0 ([8d8e6f5](https://github.com/smarlhens/riri-node-tools/commit/8d8e6f52a290ac700400fdd170b0c5eb830dfde0))


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * riri-common bumped from 0.1.4 to 0.2.0
    * riri-lockfile bumped from 0.1.0 to 0.1.1
    * riri-npm bumped from 0.1.4 to 0.2.0
    * riri-pnpm bumped from 0.1.4 to 0.2.0
    * riri-task-runner bumped from 0.1.2 to 0.1.3
    * riri-workspace bumped from 0.1.4 to 0.1.5
    * riri-yarn bumped from 0.1.4 to 0.1.5

## [0.1.4](https://github.com/smarlhens/riri-node-tools/compare/riri-npd-v0.1.3...riri-npd-v0.1.4) (2026-07-21)


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * riri-common bumped from 0.1.3 to 0.1.4
    * riri-npm bumped from 0.1.3 to 0.1.4
    * riri-pnpm bumped from 0.1.3 to 0.1.4
    * riri-task-runner bumped from 0.1.1 to 0.1.2
    * riri-workspace bumped from 0.1.3 to 0.1.4
    * riri-yarn bumped from 0.1.3 to 0.1.4

## [0.1.3](https://github.com/smarlhens/riri-node-tools/compare/riri-npd-v0.1.2...riri-npd-v0.1.3) (2026-06-23)


### Features

* **ncd:** add npm-check-deprecations tool ([454d943](https://github.com/smarlhens/riri-node-tools/commit/454d94350be8408b2b82e5e0e842772620a19932))


### Code Refactoring

* **pnpm:** gate catalog module behind catalog feature ([9b94a46](https://github.com/smarlhens/riri-node-tools/commit/9b94a464f056abaaa21d56ad972a4fc3862df14b))


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * riri-common bumped from 0.1.2 to 0.1.3
    * riri-npm bumped from 0.1.2 to 0.1.3
    * riri-pnpm bumped from 0.1.2 to 0.1.3
    * riri-task-runner bumped from 0.1.0 to 0.1.1
    * riri-workspace bumped from 0.1.2 to 0.1.3
    * riri-yarn bumped from 0.1.2 to 0.1.3

## [0.1.2](https://github.com/smarlhens/riri-node-tools/compare/riri-npd-v0.1.1...riri-npd-v0.1.2) (2026-06-09)


### Features

* distribute nce & npd as standalone cli binaries via cargo-dist ([be9f66e](https://github.com/smarlhens/riri-node-tools/commit/be9f66e52f1e96a4ec49d80885ab794943c53021))
* **npd:** resolve yarn versions from lockfile not node_modules scan ([8f4b8ec](https://github.com/smarlhens/riri-node-tools/commit/8f4b8ec52d3b8017e3434e556955454841179333))


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * riri-common bumped from 0.1.1 to 0.1.2
    * riri-npm bumped from 0.1.1 to 0.1.2
    * riri-pnpm bumped from 0.1.1 to 0.1.2
    * riri-workspace bumped from 0.1.1 to 0.1.2
    * riri-yarn bumped from 0.1.1 to 0.1.2

## [0.1.1](https://github.com/smarlhens/riri-node-tools/compare/riri-npd-v0.1.0...riri-npd-v0.1.1) (2026-05-28)


### Features

* **cli:** decouple --sort from --update gate ([ad2e029](https://github.com/smarlhens/riri-node-tools/commit/ad2e02941866152313363ca91c16a2ef0b3de1bb))
* **cli:** expand --debug output with per-step tracing ([3003312](https://github.com/smarlhens/riri-node-tools/commit/30033129362abac4c70dfd6f0f6f561aa1a2e667))
* **common:** shared .npmrc upsert helper for nce engine-strict + npd save-exact ([cf12169](https://github.com/smarlhens/riri-node-tools/commit/cf121693d4e23115e1ccba18f8c8983ad04872f9))
* **npd:** expose CLI via NAPI runCli + ship npd bin shim ([f411075](https://github.com/smarlhens/riri-node-tools/commit/f411075ff053b9650e150df2f6bcf7efad266a3c))
* **npd:** pnpm catalog support ([1d13d90](https://github.com/smarlhens/riri-node-tools/commit/1d13d904b8b8cf36baff810b247524c005b180d9))
* **npd:** pnpm resolver via importers + use fake names in fixtures ([f582097](https://github.com/smarlhens/riri-node-tools/commit/f582097facfebd4ba8b9b142e0b8b352462316ec))
* **npd:** rewrite riri-npd to consume shared crates with npm support ([4291780](https://github.com/smarlhens/riri-node-tools/commit/42917808e53eb319387a2c759df7a5985d686db2))
* **npd:** yarn resolver via node_modules scan ([c4176da](https://github.com/smarlhens/riri-node-tools/commit/c4176dae321df3b86d1d61ee0f4dc91388a022a0))
* workspace / monorepo support ([64d33c1](https://github.com/smarlhens/riri-node-tools/commit/64d33c1dc692d39edd2017a48540df84224b023a))


### Code Refactoring

* move pin-dependencies into riri-npd ([7033ea7](https://github.com/smarlhens/riri-node-tools/commit/7033ea77b3aec80456213e79488975d35bba0b79))
* **riri-npd:** inline types & parsing to decouple from riri-types & riri-npm ([9a1bf4b](https://github.com/smarlhens/riri-node-tools/commit/9a1bf4b93984496157ee68c93043a6d13fdf010d))


### Tests

* **npd:** add npm-v3 file: dependency fixture ([304ba98](https://github.com/smarlhens/riri-node-tools/commit/304ba987bd4d17d262f774a1b629cd1e19daf508))
* **npd:** add npm-v3 link: dependency fixture ([1e2964a](https://github.com/smarlhens/riri-node-tools/commit/1e2964a14ecf02ae5ce958c8971374cda5af8b6c))
* **npd:** add yarn berry v2 unpinned-deps fixture ([7f6f2ba](https://github.com/smarlhens/riri-node-tools/commit/7f6f2ba58ee215483a2761495a215285ac5dcb8b))
* **npd:** rstest #[files] auto-discovery of npd-* fixtures ([d866f83](https://github.com/smarlhens/riri-node-tools/commit/d866f83b0636221e769d4bc28978090dfa387192))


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
    * riri-npm bumped from 0.1.0 to 0.1.1
    * riri-pnpm bumped from 0.1.0 to 0.1.1
    * riri-workspace bumped from 0.1.0 to 0.1.1
    * riri-yarn bumped from 0.1.0 to 0.1.1
