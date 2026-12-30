# Changelog

## [v1.10.1](https://github.com/xmrr4t/multi-account-manager/compare/v1.10.0...v1.10.1) (2026-12-30)


### Bug Fixes

* **session:** improve Windows cookie caching and WebView readiness probing ([f3c83e6](https://github.com/xmrr4t/multi-account-manager/commit/f3c83e6188c6cdd0ca2e840f54eb034849f42a27))


### Performance Improvements

* **session:** add 60s cooldown cache for empty Windows cookie reads ([930bcba](https://github.com/xmrr4t/multi-account-manager/commit/930bcbae352df0f9f3fc7de27fdda795b430055b))

## [v1.10.0](https://github.com/xmrr4t/multi-account-manager/compare/v1.9.0...v1.10.0) (2026-12-29)


### Features

* **muse:** add Najam Mail integration and batch Muse Auto Login ([8b2d6b9](https://github.com/xmrr4t/multi-account-manager/commit/8b2d6b9ad0cea8809490ea1c263c4027aee932a6))

## [v1.9.0](https://github.com/xmrr4t/multi-account-manager/compare/v1.8.0...v1.9.0) (2026-12-28)


### Features

* **muse:** add full-fleet approval sweep, configurable concurrency, and 0-view background mode ([7674ee6](https://github.com/xmrr4t/multi-account-manager/commit/7674ee61fcbae050ca1e7dba88b58fb092d90692))

## [v1.8.0](https://github.com/xmrr4t/multi-account-manager/compare/v1.7.2...v1.8.0) (2026-12-28)


### Features

* **chat:** render interactive Muse widget options in direct and group chats ([f2a770a](https://github.com/xmrr4t/multi-account-manager/commit/f2a770a7d54f7693e85e7ab1c63e2ec4c32fe670))

## [v1.7.2](https://github.com/xmrr4t/multi-account-manager/compare/v1.7.1...v1.7.2) (2026-12-28)


### Bug Fixes

* **webview:** restore tick binding for non-Windows builds ([73e7ab8](https://github.com/xmrr4t/multi-account-manager/commit/73e7ab86b24ff9a22b4e5874553e1dc2f36b5df5))

## [v1.7.1](https://github.com/xmrr4t/multi-account-manager/compare/v1.7.0...v1.7.1) (2026-12-28)


### Bug Fixes

* **muse:** pass missing timezone arg in bridges_im and silence warning ([981f5f3](https://github.com/xmrr4t/multi-account-manager/commit/981f5f39ac60753148f6b445f047739fff4f3a68))

## [v1.7.0](https://github.com/xmrr4t/multi-account-manager/compare/v1.6.0...v1.7.0) (2026-12-27)


### Features

* **group-chat:** add per-group timezone override and Muse forwarding ([b1a3d2a](https://github.com/xmrr4t/multi-account-manager/commit/b1a3d2a9bb66e26bcd181cd501b47240b8dc275d))

## [v1.6.0](https://github.com/xmrr4t/multi-account-manager/compare/v1.5.0...v1.6.0) (2026-12-27)


### Features

* **group-chat:** make max group chat members configurable ([4e346ee](https://github.com/xmrr4t/multi-account-manager/commit/4e346ee8240c5784ffd304ea750c3377f8c95f3c))

## [v1.5.0](https://github.com/xmrr4t/multi-account-manager/compare/v1.4.0...v1.5.0) (2026-12-27)


### Features

* **muse:** add native in_reply_to threading and static Muse avatar ([d4e89ab](https://github.com/xmrr4t/multi-account-manager/commit/d4e89ab5c6197aa8757be2815b2228bcee602644))

## [v1.4.0](https://github.com/xmrr4t/multi-account-manager/compare/v1.3.0...v1.4.0) (2026-12-27)


### Features

* **group-chat:** improve Muse sync accuracy, round status UX, and quote targeting ([08395c9](https://github.com/xmrr4t/multi-account-manager/commit/08395c90c27f8a33c3f7499caa8c556bbe5bbb1d))


### Bug Fixes

* **startup:** eliminate theme flash and defer Windows window reveal ([cbf25eb](https://github.com/xmrr4t/multi-account-manager/commit/cbf25eb4501a214189627f924d75ba04152b96b6))

## [v1.3.0](https://github.com/xmrr4t/multi-account-manager/compare/v1.2.1...v1.3.0) (2026-12-26)


### Features

* **muse:** switch Meta display name sync to manual action ([933a123](https://github.com/xmrr4t/multi-account-manager/commit/933a1234afb1adc11156139444e3dcd1518170ce))

## [v1.2.1](https://github.com/xmrr4t/multi-account-manager/compare/v1.2.0...v1.2.1) (2026-12-26)


### Bug Fixes

* **accounts:** improve list auto-scroll, offline presence, and sync prefs ([b37a276](https://github.com/xmrr4t/multi-account-manager/commit/b37a276a40e1dad1d34ee53bf3d842c2ce0de9a9))

## [v1.2.0](https://github.com/xmrr4t/multi-account-manager/compare/v1.1.1...v1.2.0) (2026-12-26)


### Features

* **muse:** add message template quick-paste and WebView status strip ([3407c4d](https://github.com/xmrr4t/multi-account-manager/commit/3407c4d9a77e9fc04e1a97faaf2867e5f4751620))

## [v1.1.1](https://github.com/xmrr4t/multi-account-manager/compare/v1.1.0...v1.1.1) (2026-12-25)


### Bug Fixes

* **acl:** allow batch_import_accounts and missing Tauri commands in manager capability ([4b5a995](https://github.com/xmrr4t/multi-account-manager/commit/4b5a99582726b9890fe1804c81c45cb1abe6a95d))
* **acl:** register missing commands in build.rs and manager capability ([700112b](https://github.com/xmrr4t/multi-account-manager/commit/700112bf1c977dd77269dc2b08b2f5567f5a84ee))

## [v1.1.0](https://github.com/xmrr4t/multi-account-manager/compare/v1.0.4...v1.1.0) (2026-12-25)


### Features

* **proxy-pool:** add Import Proxy .txt, Health Check Alive/Dead summary, and sticky modal layout ([989aabe](https://github.com/xmrr4t/multi-account-manager/commit/989aabe32f7816b5a30641f169e706721c5d38c8))

## [v1.0.4](https://github.com/xmrr4t/multi-account-manager/compare/v1.0.3...v1.0.4) (2026-12-24)


### Bug Fixes

* **muse:** clear stale identity hint on logout and speed up re-login probe ([844c066](https://github.com/xmrr4t/multi-account-manager/commit/844c06628b1afe1d35ca01516a744e94d717e1f0))

## [v1.0.3](https://github.com/xmrr4t/multi-account-manager/compare/v1.0.2...v1.0.3) (2026-12-24)


### Bug Fixes

* **muse:** sync display name on Meta Accounts Center email change and unify pending placeholder ([90ce4c4](https://github.com/xmrr4t/multi-account-manager/commit/90ce4c43b1381b7cff6914b396a750847d2a300e))

## [v1.0.2](https://github.com/xmrr4t/multi-account-manager/compare/v1.0.1...v1.0.2) (2026-12-23)


### Bug Fixes

* **muse:** allow right-panel approval cards inside aside and auto-open background review ([18f10bd](https://github.com/xmrr4t/multi-account-manager/commit/18f10bdb937cb8b83ddcd19aa27aa6e3be826e08))
* **ui:** render Markdown release notes cleanly in update modal ([8584b03](https://github.com/xmrr4t/multi-account-manager/commit/8584b03703a4d6791a3339f8b501b593c6708051))

## [v1.0.1](https://github.com/xmrr4t/multi-account-manager/compare/v1.0.0...v1.0.1) (2026-12-22)


### Bug Fixes

* **muse:** support Radix Always Allow dropdown and prevent protocol poller race ([fcd3a11](https://github.com/xmrr4t/multi-account-manager/commit/fcd3a115cbf6e715d4450cbd2e6ee8a6e452b73c))

## [v1.0.0](https://github.com/xmrr4t/multi-account-manager/releases/tag/v1.0.0) (2026-12-22)

* First release
