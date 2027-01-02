# Changelog

## [0.3.8](https://github.com/home-operations/drm-exporter/compare/0.3.7...0.3.8) (2027-01-02)


### Miscellaneous Chores

* **github-action:** update action codecov/codecov-action (v7.1.1 → v7.2.0) ([#247](https://github.com/home-operations/drm-exporter/issues/247)) ([0088e92](https://github.com/home-operations/drm-exporter/commit/0088e92381591c06f11956f4c47ae9317256875f))
* **github-action:** update action jdx/mise-action (v5.6.2 → v5.7.0) ([#249](https://github.com/home-operations/drm-exporter/issues/249)) ([8f56ecd](https://github.com/home-operations/drm-exporter/commit/8f56ecd9266160cf09938af948e3287f541f4d1b))
* **github-action:** update action jdx/mise-action (v5.7.0 → v5.7.1) ([#252](https://github.com/home-operations/drm-exporter/issues/252)) ([733202f](https://github.com/home-operations/drm-exporter/commit/733202f53dc954845b4863b27d711a49723208f2))
* **github-action:** update action jdx/mise-action (v5.7.1 → v5.8.0) ([#254](https://github.com/home-operations/drm-exporter/issues/254)) ([d2ea8bd](https://github.com/home-operations/drm-exporter/commit/d2ea8bd714356a6776b6926afd5f6380f89288b0))
* **github-action:** update action zizmorcore/zizmor-action (v0.9.2 → v0.10.0) ([#256](https://github.com/home-operations/drm-exporter/issues/256)) ([f51bbc5](https://github.com/home-operations/drm-exporter/commit/f51bbc53a4b519442e26013c6c21d00e919d01bd))
* **mise:** update tool github:oxc-project/oxc (0.84.0 → 0.85.0) ([#253](https://github.com/home-operations/drm-exporter/issues/253)) ([50ab7f8](https://github.com/home-operations/drm-exporter/commit/50ab7f8d375e1d7d1a10e173b162ed241c61a351))
* **mise:** update tool rust (1.100.1 → 1.101.0) ([#250](https://github.com/home-operations/drm-exporter/issues/250)) ([2908217](https://github.com/home-operations/drm-exporter/commit/2908217c6a267a03f3788fc3715565d225b61b34))
* **mise:** update tool zizmor (1.33.1 → 1.34.0) ([#257](https://github.com/home-operations/drm-exporter/issues/257)) ([fba36d8](https://github.com/home-operations/drm-exporter/commit/fba36d87bce745c32dbe66f1c648d596ef311c4f))
* **rust:** update crate anyhow (1.0.105 → 1.0.106) ([#255](https://github.com/home-operations/drm-exporter/issues/255)) ([884b153](https://github.com/home-operations/drm-exporter/commit/884b15304baf43b85d4549aafbaff429ae57cd87))
* **rust:** update crate anyhow (1.0.106 → 1.0.107) ([#258](https://github.com/home-operations/drm-exporter/issues/258)) ([ec292d9](https://github.com/home-operations/drm-exporter/commit/ec292d984c0218949f50c8df460f42c474e667e5))
* **rust:** update crate mimalloc to v3 ([#246](https://github.com/home-operations/drm-exporter/issues/246)) ([c8d80f4](https://github.com/home-operations/drm-exporter/commit/c8d80f40d70f5ce30ab3922c229e1fe221da16ad))
* **rust:** update crate tokio (1.55.0 → 1.55.1) ([#251](https://github.com/home-operations/drm-exporter/issues/251)) ([468caa2](https://github.com/home-operations/drm-exporter/commit/468caa2f71198b49df02cf694ae245ec25ecb615))

## [0.3.7](https://github.com/home-operations/drm-exporter/compare/0.3.6...0.3.7) (2026-12-22)


### Bug Fixes

* **container:** update image mirror.gcr.io/curlimages/curl (11e64e2 → 3fb7e13) ([#173](https://github.com/home-operations/drm-exporter/issues/173)) ([b4cc346](https://github.com/home-operations/drm-exporter/commit/b4cc346a0a1d2b5b670178e904396f6ec4b7d4fb))
* **helm:** use /healthz in the smoke test and install notes ([#245](https://github.com/home-operations/drm-exporter/issues/245)) ([bf01461](https://github.com/home-operations/drm-exporter/commit/bf01461040de2f270fd4be4e74123c188ff8a4ae))


### Code Refactoring

* replace tiny_http with axum and bump rust to 1.100.1 ([#244](https://github.com/home-operations/drm-exporter/issues/244)) ([b37f262](https://github.com/home-operations/drm-exporter/commit/b37f2629f35d13fd3129f7e02b9790a80d29019d))


### Continuous Integration

* mark issues and PRs stale after 180 days, close 14 days later ([2425d9c](https://github.com/home-operations/drm-exporter/commit/2425d9cec86546cdd1ea4d428e14a02cd1a6e0ae))
* **release:** compress image layers with zstd ([98f8ae4](https://github.com/home-operations/drm-exporter/commit/98f8ae40fe69f6fe817575150214f0f41c1d6d7c))
* replace the shared workflow-lint action with zizmor-action ([334ae5a](https://github.com/home-operations/drm-exporter/commit/334ae5a56d6c590b8e798533e7f452b951a9c486))


### Miscellaneous Chores

* **container:** update image mirror.gcr.io/curlimages/curl (8.23.0 → 8.24.0) ([#223](https://github.com/home-operations/drm-exporter/issues/223)) ([752c692](https://github.com/home-operations/drm-exporter/commit/752c692ae27596f8d0f3d7483f7d5f9a7f14496c))
* **github-action:** update action docker/github-builder (v1.18.1 → v1.19.0) ([#180](https://github.com/home-operations/drm-exporter/issues/180)) ([72a35ca](https://github.com/home-operations/drm-exporter/commit/72a35ca941a123f741520e40644c437c3aebc048))
* **github-action:** update action docker/github-builder (v1.21.0 → v1.22.0) ([#237](https://github.com/home-operations/drm-exporter/issues/237)) ([c0f1e0f](https://github.com/home-operations/drm-exporter/commit/c0f1e0f11bf8d3e7a61e9ce454a3d2556fcf4928))
* **github-action:** update action docker/login-action (v4.6.0 → v4.7.0) ([#171](https://github.com/home-operations/drm-exporter/issues/171)) ([762166b](https://github.com/home-operations/drm-exporter/commit/762166bb62cd9329871c4d00bc5b02b6350cc3dc))
* **github-action:** update action docker/login-action (v4.7.0 → v4.8.0) ([#179](https://github.com/home-operations/drm-exporter/issues/179)) ([bba2c43](https://github.com/home-operations/drm-exporter/commit/bba2c43e3d2a54d662db1b89001f30393d0e8ddd))
* **github-action:** update action googleapis/release-please-action (v5.0.0 → v5.0.2) ([#227](https://github.com/home-operations/drm-exporter/issues/227)) ([4cfffde](https://github.com/home-operations/drm-exporter/commit/4cfffde96d7a138d6d5bc4426db0b27dbc1dd3c8))
* **github-action:** update action googleapis/release-please-action (v5.0.2 → v5.0.3) ([#232](https://github.com/home-operations/drm-exporter/issues/232)) ([f0cbe58](https://github.com/home-operations/drm-exporter/commit/f0cbe58b146322438ddf62e98e9612ec85685cf9))
* **github-action:** update action jdx/mise-action (v5.2.10 → v5.3.0) ([#199](https://github.com/home-operations/drm-exporter/issues/199)) ([9fbf020](https://github.com/home-operations/drm-exporter/commit/9fbf0209c51a260d362acc3d40e6bb9e21b29254))
* **github-action:** update action jdx/mise-action (v5.2.2 → v5.2.3) ([#172](https://github.com/home-operations/drm-exporter/issues/172)) ([9db2db2](https://github.com/home-operations/drm-exporter/commit/9db2db2ce2b334c45d3b57aed2baed5241eb1df6))
* **github-action:** update action jdx/mise-action (v5.2.3 → v5.2.4) ([#175](https://github.com/home-operations/drm-exporter/issues/175)) ([0d461a1](https://github.com/home-operations/drm-exporter/commit/0d461a1daaffb0c82d1883c9a8482ce3cd4b1b85))
* **github-action:** update action jdx/mise-action (v5.2.4 → v5.2.5) ([#176](https://github.com/home-operations/drm-exporter/issues/176)) ([3fdf3b1](https://github.com/home-operations/drm-exporter/commit/3fdf3b1a7f3ef5cfa920e08fd60d9a9330d6af10))
* **github-action:** update action jdx/mise-action (v5.2.6 → v5.2.7) ([#182](https://github.com/home-operations/drm-exporter/issues/182)) ([4ab61ea](https://github.com/home-operations/drm-exporter/commit/4ab61ea7a29509f0cc050c264889aa8d767d0af5))
* **github-action:** update action jdx/mise-action (v5.2.7 → v5.2.8) ([#185](https://github.com/home-operations/drm-exporter/issues/185)) ([e1de290](https://github.com/home-operations/drm-exporter/commit/e1de2900bf26a15644f6cb32e44be4e3a28af1f3))
* **github-action:** update action jdx/mise-action (v5.2.8 → v5.2.9) ([#191](https://github.com/home-operations/drm-exporter/issues/191)) ([abddc79](https://github.com/home-operations/drm-exporter/commit/abddc79ad4c599049933604c43bbbb333c5f667a))
* **github-action:** update action jdx/mise-action (v5.3.0 → v5.4.0) ([#211](https://github.com/home-operations/drm-exporter/issues/211)) ([aabf5b8](https://github.com/home-operations/drm-exporter/commit/aabf5b82e23effd8a6fbc1d2a9009dda07b67605))
* **github-action:** update action jdx/mise-action (v5.5.0 → v5.6.0) ([#226](https://github.com/home-operations/drm-exporter/issues/226)) ([4eb37f6](https://github.com/home-operations/drm-exporter/commit/4eb37f66e7e6da0ebb2dd61b8f13544ed366ce52))
* **github-action:** update action jdx/mise-action (v5.6.0 → v5.6.1) ([#231](https://github.com/home-operations/drm-exporter/issues/231)) ([e360c08](https://github.com/home-operations/drm-exporter/commit/e360c088ec331f1e712d5a5fa00ecc9a644959a4))
* **github-action:** update action jdx/mise-action (v5.6.1 → v5.6.2) ([#236](https://github.com/home-operations/drm-exporter/issues/236)) ([31b5c21](https://github.com/home-operations/drm-exporter/commit/31b5c219145687664d1c03b5cc85354384ebdaea))
* **github-action:** update action zizmorcore/zizmor-action (v0.8.1 → v0.9.2) ([#200](https://github.com/home-operations/drm-exporter/issues/200)) ([b98f6db](https://github.com/home-operations/drm-exporter/commit/b98f6dbb0be051705f029402c86e660a8e8c6a34))
* **github-action:** update github-actions ([#177](https://github.com/home-operations/drm-exporter/issues/177)) ([9a0d2b2](https://github.com/home-operations/drm-exporter/commit/9a0d2b2054a0157503bb5357d8646d5a4c0e40e4))
* **github-action:** update github-actions ([#194](https://github.com/home-operations/drm-exporter/issues/194)) ([a8ea9a1](https://github.com/home-operations/drm-exporter/commit/a8ea9a1a32543e68a5245f13ccb9f84aae60b833))
* **github-action:** update github-actions ([#216](https://github.com/home-operations/drm-exporter/issues/216)) ([e86af2d](https://github.com/home-operations/drm-exporter/commit/e86af2d5be910c9b575af3c0f2201215e21e73b0))
* **github-action:** update github-actions ([#242](https://github.com/home-operations/drm-exporter/issues/242)) ([a1b01d0](https://github.com/home-operations/drm-exporter/commit/a1b01d06c330556ca1220885eebe9ed50828ebee))
* **github-release:** update release helm-unittest/helm-unittest (v1.2.1 → v1.3.0) ([#206](https://github.com/home-operations/drm-exporter/issues/206)) ([b7d3337](https://github.com/home-operations/drm-exporter/commit/b7d33376dea77ce5acfb26b2ca0cbfdfccca45dd))
* **mise:** install oxfmt from GitHub releases ([#188](https://github.com/home-operations/drm-exporter/issues/188)) ([8bff411](https://github.com/home-operations/drm-exporter/commit/8bff411ddd20813415357a9ac6788406e083c4ba))
* **mise:** update mise tools ([#193](https://github.com/home-operations/drm-exporter/issues/193)) ([40401b0](https://github.com/home-operations/drm-exporter/commit/40401b0253c6b2ce9205a906fc64d6630e9e4e77))
* **mise:** update mise tools ([#205](https://github.com/home-operations/drm-exporter/issues/205)) ([38c7268](https://github.com/home-operations/drm-exporter/commit/38c72685b82b1ccbd7ecbf3440a60be7c94ff43c))
* **mise:** update mise tools ([#222](https://github.com/home-operations/drm-exporter/issues/222)) ([f6360dd](https://github.com/home-operations/drm-exporter/commit/f6360dd0668542a6c30b5909f3795586912703ee))
* **mise:** update tool aqua:dadav/helm-schema (0.24.0 → 0.25.0) ([#235](https://github.com/home-operations/drm-exporter/issues/235)) ([60c073b](https://github.com/home-operations/drm-exporter/commit/60c073b956fb147766344529f38d820395163bca))
* **mise:** update tool aqua:embarkstudios/cargo-deny (0.21.0 → 0.22.0) ([#195](https://github.com/home-operations/drm-exporter/issues/195)) ([cf29c4b](https://github.com/home-operations/drm-exporter/commit/cf29c4bb2b4000adf48fa4b174e61eaa84545967))
* **mise:** update tool aqua:embarkstudios/cargo-deny (0.22.1 → 0.22.2) ([#210](https://github.com/home-operations/drm-exporter/issues/210)) ([e0659a9](https://github.com/home-operations/drm-exporter/commit/e0659a92216746b29781c4171d34cfc99802f5f8))
* **mise:** update tool aqua:embarkstudios/cargo-deny (0.22.2 → 0.22.3) ([#218](https://github.com/home-operations/drm-exporter/issues/218)) ([498ba9f](https://github.com/home-operations/drm-exporter/commit/498ba9f4b0df950513104a4add8e330fc74aede0))
* **mise:** update tool aqua:taiki-e/cargo-llvm-cov (0.9.1 → 0.9.2) ([#197](https://github.com/home-operations/drm-exporter/issues/197)) ([4e74120](https://github.com/home-operations/drm-exporter/commit/4e74120d7d12c408cc84e76b1cbd4315d1c23e6e))
* **mise:** update tool aqua:taiki-e/cargo-llvm-cov (0.9.2 → 0.9.3) ([#219](https://github.com/home-operations/drm-exporter/issues/219)) ([f259ea8](https://github.com/home-operations/drm-exporter/commit/f259ea8a0db6e23cd7c36646faede9bfd0ba8513))
* **mise:** update tool cosign (3.1.5 → 3.1.6) ([#207](https://github.com/home-operations/drm-exporter/issues/207)) ([46cb70b](https://github.com/home-operations/drm-exporter/commit/46cb70bbcf2abe4843f89685b6bfc7006ccd0501))
* **mise:** update tool cosign (3.1.6 → 3.1.7) ([#240](https://github.com/home-operations/drm-exporter/issues/240)) ([779f479](https://github.com/home-operations/drm-exporter/commit/779f4790ff6ca318b602ea46b895cff405d53eeb))
* **mise:** update tool github:oxc-project/oxc (0.75.0 → 0.78.0) ([#189](https://github.com/home-operations/drm-exporter/issues/189)) ([328bb9c](https://github.com/home-operations/drm-exporter/commit/328bb9c0acbcff9bcef5b0f81060d75c5fcf9b4d))
* **mise:** update tool github:oxc-project/oxc (0.79.0 → 0.80.0) ([#203](https://github.com/home-operations/drm-exporter/issues/203)) ([e8f1220](https://github.com/home-operations/drm-exporter/commit/e8f122005bc8918901c02e1a8f99bbd9bcbbf40c))
* **mise:** update tool github:oxc-project/oxc (0.80.0 → 0.81.0) ([#212](https://github.com/home-operations/drm-exporter/issues/212)) ([d64f19f](https://github.com/home-operations/drm-exporter/commit/d64f19fdaaa13cc6834b5a7baacd96c4c7e7bf30))
* **mise:** update tool github:oxc-project/oxc (0.81.0 → 0.82.0) ([#224](https://github.com/home-operations/drm-exporter/issues/224)) ([5490dc8](https://github.com/home-operations/drm-exporter/commit/5490dc8a7ec61ed87c465810f2275e89edbcec2e))
* **mise:** update tool github:oxc-project/oxc (0.82.0 → 0.83.0) ([#234](https://github.com/home-operations/drm-exporter/issues/234)) ([f31b583](https://github.com/home-operations/drm-exporter/commit/f31b5835812720819efa55078db8bc58f2223901))
* **mise:** update tool github:oxc-project/oxc (0.83.0 → 0.84.0) ([#243](https://github.com/home-operations/drm-exporter/issues/243)) ([a5ac9b0](https://github.com/home-operations/drm-exporter/commit/a5ac9b0a54d9c6aadded3df6f5201bbbfed44088))
* **mise:** update tool helm (4.3.1 → 4.3.2) ([#186](https://github.com/home-operations/drm-exporter/issues/186)) ([59804d8](https://github.com/home-operations/drm-exporter/commit/59804d86b83d8e131430d101901b579bd103b9ba))
* **mise:** update tool helm-docs (1.14.2 → 1.15.0) ([#213](https://github.com/home-operations/drm-exporter/issues/213)) ([dc0798c](https://github.com/home-operations/drm-exporter/commit/dc0798cad56d08873e6ac4486bf930922eab60de))
* **mise:** update tool helm-docs (1.15.0 → 1.15.1) ([#214](https://github.com/home-operations/drm-exporter/issues/214)) ([ed43697](https://github.com/home-operations/drm-exporter/commit/ed4369790338e5d632ffd8d2fb3c54848938e495))
* **mise:** update tool helm-docs (1.15.1 → 1.16.0) ([#238](https://github.com/home-operations/drm-exporter/issues/238)) ([54ad67e](https://github.com/home-operations/drm-exporter/commit/54ad67e2bbf9a7aad06a421faa41a60b3bc6bb9c))
* **mise:** update tool helm-docs (1.16.0 → 1.16.1) ([#239](https://github.com/home-operations/drm-exporter/issues/239)) ([7f13d59](https://github.com/home-operations/drm-exporter/commit/7f13d59b4c78a7f3aa22277d0a2b4f99d8cfb3eb))
* **mise:** update tool lefthook (2.2.2 → 2.2.3) ([#204](https://github.com/home-operations/drm-exporter/issues/204)) ([b2eef12](https://github.com/home-operations/drm-exporter/commit/b2eef12208b370892a90ce6ba15f6b61af2cc3eb))
* **mise:** update tool lefthook (2.2.3 → 2.2.4) ([#208](https://github.com/home-operations/drm-exporter/issues/208)) ([793fe6b](https://github.com/home-operations/drm-exporter/commit/793fe6bdf530ad18eab701a181566c0ad2825d49))
* **mise:** update tool lefthook (2.2.4 → 2.3.0) ([#220](https://github.com/home-operations/drm-exporter/issues/220)) ([3021bc9](https://github.com/home-operations/drm-exporter/commit/3021bc9081f88f60e204ee36619454fed54f4ff7))
* **mise:** update tool lefthook (2.3.0 → 2.3.1) ([#221](https://github.com/home-operations/drm-exporter/issues/221)) ([5c3365b](https://github.com/home-operations/drm-exporter/commit/5c3365bfeef0c222a64c96181271ba66d95ef2e2))
* **mise:** update tool lefthook (2.3.1 → 2.3.2) ([#225](https://github.com/home-operations/drm-exporter/issues/225)) ([b079fbd](https://github.com/home-operations/drm-exporter/commit/b079fbd8136d9380b3285c05fd60861976f72ab9))
* **mise:** update tool lefthook (2.3.2 → 2.3.3) ([#233](https://github.com/home-operations/drm-exporter/issues/233)) ([ff5ca07](https://github.com/home-operations/drm-exporter/commit/ff5ca07e8b0df8f1872a45066ff1904a160faaf5))
* **mise:** update tool oxfmt (0.74.0 → 0.75.0) ([#174](https://github.com/home-operations/drm-exporter/issues/174)) ([604c5dc](https://github.com/home-operations/drm-exporter/commit/604c5dce127acae812c20bc325ce98f334da829c))
* **mise:** update tool rust (1.100.0 → 1.100.1) ([#209](https://github.com/home-operations/drm-exporter/issues/209)) ([7a41dfd](https://github.com/home-operations/drm-exporter/commit/7a41dfd605d027513192d38addb05e12088e9326))
* **mise:** update tool rust (1.99.1 → 1.100.0) ([#184](https://github.com/home-operations/drm-exporter/issues/184)) ([86dd853](https://github.com/home-operations/drm-exporter/commit/86dd85366af44027f68c6bd448d682e70541e3f2))
* **mise:** update tool shellcheck (0.11.0 → 0.12.0) ([#217](https://github.com/home-operations/drm-exporter/issues/217)) ([7e5276f](https://github.com/home-operations/drm-exporter/commit/7e5276f91fad668fe49991f1741859d6261bfd41))
* **mise:** update tool yq (4.54.1 → 4.54.2) ([#181](https://github.com/home-operations/drm-exporter/issues/181)) ([938a13f](https://github.com/home-operations/drm-exporter/commit/938a13f7965dc6ba7ff361b8ac00aa2bee0e3fc7))
* **mise:** update tool yq (4.54.2 → 4.54.3) ([#183](https://github.com/home-operations/drm-exporter/issues/183)) ([cb7cc90](https://github.com/home-operations/drm-exporter/commit/cb7cc9025be7f2be2e0d336a6ecfc6bbb03d88e5))
* **mise:** update tool yq (4.54.3 → 4.55.1) ([#230](https://github.com/home-operations/drm-exporter/issues/230)) ([5e52388](https://github.com/home-operations/drm-exporter/commit/5e52388393d75f9e3fa9f64a40c9321a595a2351))
* **mise:** update tool zizmor (1.31.1 → 1.32.0) ([#178](https://github.com/home-operations/drm-exporter/issues/178)) ([173d89d](https://github.com/home-operations/drm-exporter/commit/173d89d2dfc67d56b4b955582f719cd36d2149a6))
* **mise:** update tool zizmor (1.32.0 → 1.33.0) ([#201](https://github.com/home-operations/drm-exporter/issues/201)) ([dae7cbf](https://github.com/home-operations/drm-exporter/commit/dae7cbf56692f6fd33c43b58fcb01d950ad3cdd9))
* **mise:** update tool zizmor (1.33.0 → 1.33.1) ([#202](https://github.com/home-operations/drm-exporter/issues/202)) ([b9dc483](https://github.com/home-operations/drm-exporter/commit/b9dc4831cc118935e4ab3e6b5e82b8d1dffb22c8))
* **renovate:** extend the org preset from home-operations/.github ([95727b6](https://github.com/home-operations/drm-exporter/commit/95727b628c89f78b1a7c3cea766961c4cb2c9f87))
* **rust:** update crate anyhow (1.0.104 → 1.0.105) ([#196](https://github.com/home-operations/drm-exporter/issues/196)) ([5fb4a09](https://github.com/home-operations/drm-exporter/commit/5fb4a095aff5c89ead7cfb7162ede740a4ccf20e))
* **rust:** update crate clap (4.6.7 → 4.6.8) ([#187](https://github.com/home-operations/drm-exporter/issues/187)) ([038a34f](https://github.com/home-operations/drm-exporter/commit/038a34fed139e29cfc9e40429dbcf5f30913d7cd))
* **rust:** update crate clap (4.6.8 → 4.6.9) ([#192](https://github.com/home-operations/drm-exporter/issues/192)) ([2f72952](https://github.com/home-operations/drm-exporter/commit/2f72952cb2b90154cede011e36ef8636820750b4))
* **rust:** update crate clap (4.6.9 → 4.6.10) ([#198](https://github.com/home-operations/drm-exporter/issues/198)) ([07c252e](https://github.com/home-operations/drm-exporter/commit/07c252e72888c3d34b9404810f8808b289fbface))
* **rust:** update crate ctrlc (3.5.2 → 3.5.3) ([#190](https://github.com/home-operations/drm-exporter/issues/190)) ([b6dee41](https://github.com/home-operations/drm-exporter/commit/b6dee41fc7947eef2167fdb47972df811d2b796d))
* **rust:** update crate ctrlc (3.5.3 → 3.5.4) ([#215](https://github.com/home-operations/drm-exporter/issues/215)) ([bda8090](https://github.com/home-operations/drm-exporter/commit/bda8090f8b1ad23d208ce0677aecc6609d2b83eb))
* **rust:** update crate tokio (1.54.1 → 1.54.2) ([#228](https://github.com/home-operations/drm-exporter/issues/228)) ([2eee80b](https://github.com/home-operations/drm-exporter/commit/2eee80b5b4e627203b0eed56dec108dc05314937))
* **rust:** update crate tokio (1.54.2 → 1.55.0) ([#241](https://github.com/home-operations/drm-exporter/issues/241)) ([28494b3](https://github.com/home-operations/drm-exporter/commit/28494b39cac62de03b51482224b2823b44e13c28))
* **rust:** update tokio-tracing monorepo ([#229](https://github.com/home-operations/drm-exporter/issues/229)) ([bf678d2](https://github.com/home-operations/drm-exporter/commit/bf678d2747493227c64d7cc94edcbbcbdccddc94))

## [0.3.6](https://github.com/home-operations/drm-exporter/compare/0.3.5...0.3.6) (2026-10-24)


### Features

* **container:** update image mirror.gcr.io/curlimages/curl (8.22.0 → 8.23.0) ([#159](https://github.com/home-operations/drm-exporter/issues/159)) ([6d09721](https://github.com/home-operations/drm-exporter/commit/6d097216876d97a5a085b9f7ae6b6c4adabce93e))
* **rust:** update crate qmlib (2.2.2 → 2.3.0) ([#160](https://github.com/home-operations/drm-exporter/issues/160)) ([e4dd5af](https://github.com/home-operations/drm-exporter/commit/e4dd5aff093fd4386f73fde5c37890c1c8e168ac))
* **rust:** update crate tokio (1.53.3 → 1.54.1) ([#169](https://github.com/home-operations/drm-exporter/issues/169)) ([482b189](https://github.com/home-operations/drm-exporter/commit/482b1894af2a13a530e88ab5fa47e8c683748840))


### Miscellaneous Chores

* **github-action:** update action docker/github-builder (v1.18.0 → v1.18.1) ([#168](https://github.com/home-operations/drm-exporter/issues/168)) ([fdea09b](https://github.com/home-operations/drm-exporter/commit/fdea09b7680b22460cd0c908b859212151af83a6))
* **github-action:** update action jdx/mise-action (v5.1.2 → v5.2.0) ([#157](https://github.com/home-operations/drm-exporter/issues/157)) ([0547ee5](https://github.com/home-operations/drm-exporter/commit/0547ee5efc1aa4af24b7a38e81b03e3c7878bf69))
* **github-action:** update action jdx/mise-action (v5.2.1 → v5.2.2) ([#167](https://github.com/home-operations/drm-exporter/issues/167)) ([f586f47](https://github.com/home-operations/drm-exporter/commit/f586f47a699e5333ee655448c4eee279d7b85ea7))
* **github-action:** update action swatinem/rust-cache (v2.9.2 → v2.9.3) ([#165](https://github.com/home-operations/drm-exporter/issues/165)) ([9a6d6ab](https://github.com/home-operations/drm-exporter/commit/9a6d6ab10099363c4f9c9b10b660ee3cdf951398))
* **github-action:** update github-actions ([#162](https://github.com/home-operations/drm-exporter/issues/162)) ([065f239](https://github.com/home-operations/drm-exporter/commit/065f239fd66d7b36ddfa136fea817700af8e75bd))
* **mise:** update mise tools ([#154](https://github.com/home-operations/drm-exporter/issues/154)) ([77ca3d7](https://github.com/home-operations/drm-exporter/commit/77ca3d7a36b6356d000fb46fd1530190f9c185ed))
* **mise:** update tool aqua:dadav/helm-schema (0.23.5 → 0.24.0) ([#161](https://github.com/home-operations/drm-exporter/issues/161)) ([43559b5](https://github.com/home-operations/drm-exporter/commit/43559b57e34f3b1331bbd0567f0ad48fe37c9583))
* **mise:** update tool cosign (3.1.3 → 3.1.4) ([#166](https://github.com/home-operations/drm-exporter/issues/166)) ([ad71cea](https://github.com/home-operations/drm-exporter/commit/ad71cea2202ed497392c7e31efee99c3ee501757))
* **mise:** update tool oxfmt (0.72.0 → 0.73.0) ([#158](https://github.com/home-operations/drm-exporter/issues/158)) ([d174c59](https://github.com/home-operations/drm-exporter/commit/d174c5946c891431558d73394d1b1fe5386bdf59))
* **mise:** update tool oxfmt (0.73.0 → 0.74.0) ([#163](https://github.com/home-operations/drm-exporter/issues/163)) ([8160799](https://github.com/home-operations/drm-exporter/commit/81607994ac540f71a41a3a1a3096d6196d70f894))
* **mise:** update tool rust (1.99.0 → 1.99.1) ([#156](https://github.com/home-operations/drm-exporter/issues/156)) ([195d04d](https://github.com/home-operations/drm-exporter/commit/195d04dbcf01eff4363c3a9480dd174d6ec4232f))

## [0.3.5](https://github.com/home-operations/drm-exporter/compare/0.3.4...0.3.5) (2026-10-18)


### Bug Fixes

* **mise:** restore generated lock sidecars ([b96b03d](https://github.com/home-operations/drm-exporter/commit/b96b03d8a0422d948cb8c9f738e12eb31504c072))
* **rust:** update crate tokio (1.53.1 → 1.53.2) ([#138](https://github.com/home-operations/drm-exporter/issues/138)) ([63902d3](https://github.com/home-operations/drm-exporter/commit/63902d3dea024cd7e56e86c682b8f5dd544a6d05))
* **rust:** update crate tokio (1.53.2 → 1.53.3) ([#153](https://github.com/home-operations/drm-exporter/issues/153)) ([5392051](https://github.com/home-operations/drm-exporter/commit/53920519c651aa9656038bc85ab99999061a13e3))
* **rust:** update opentelemetry-rust monorepo (0.33.0 → 0.33.1) ([#150](https://github.com/home-operations/drm-exporter/issues/150)) ([26c669a](https://github.com/home-operations/drm-exporter/commit/26c669a61ec82ecdadb5ed375441d478a84091b9))


### Continuous Integration

* **renovate:** regenerate generated files on Renovate pull requests ([#149](https://github.com/home-operations/drm-exporter/issues/149)) ([ffd5e17](https://github.com/home-operations/drm-exporter/commit/ffd5e178546cf69706083001432cf1fd503175c5))
* **renovate:** remove the dispatch workflow ([d65a27e](https://github.com/home-operations/drm-exporter/commit/d65a27e40302a0b26d8537533accf6b0ece135a4))


### Miscellaneous Chores

* **github-action:** update action actions/upload-artifact (v7.0.1 → v7.0.2) ([#142](https://github.com/home-operations/drm-exporter/issues/142)) ([481f218](https://github.com/home-operations/drm-exporter/commit/481f218be628ed7a2a2eb7ec9e742e3945880a07))
* **github-action:** update action jdx/mise-action (v4.3.0 → v5.0.0) ([#131](https://github.com/home-operations/drm-exporter/issues/131)) ([012fbf3](https://github.com/home-operations/drm-exporter/commit/012fbf3cc74ec54d4905bc89fba6867a34fc9830))
* **github-action:** update action jdx/mise-action (v5.0.0 → v5.0.1) ([#135](https://github.com/home-operations/drm-exporter/issues/135)) ([8191153](https://github.com/home-operations/drm-exporter/commit/8191153b454f8dd87d368bc385eac756a6959b5e))
* **github-action:** update action jdx/mise-action (v5.0.1 → v5.1.1) ([#139](https://github.com/home-operations/drm-exporter/issues/139)) ([63f7307](https://github.com/home-operations/drm-exporter/commit/63f7307cf04c2be1b04fb0c09d54c3c87747acb7))
* **github-action:** update github-actions ([#151](https://github.com/home-operations/drm-exporter/issues/151)) ([b28d284](https://github.com/home-operations/drm-exporter/commit/b28d28466b57f9fd43a4d4121b8c968228e4d664))
* **github-release:** update release helm-unittest/helm-unittest (v1.1.2 → v1.2.0) ([#130](https://github.com/home-operations/drm-exporter/issues/130)) ([5c6a51f](https://github.com/home-operations/drm-exporter/commit/5c6a51f194d74a9af06e8ca40ca622f6350c634d))
* **github-release:** update release helm-unittest/helm-unittest (v1.2.0 → v1.2.1) ([#134](https://github.com/home-operations/drm-exporter/issues/134)) ([8e48911](https://github.com/home-operations/drm-exporter/commit/8e48911bd2fde10aa5a9bb9e48c1ddcc3dfd3d4f))
* **mise:** update tool lefthook (2.1.14 → 2.1.15) ([#133](https://github.com/home-operations/drm-exporter/issues/133)) ([8189ead](https://github.com/home-operations/drm-exporter/commit/8189ead26306ba933093d4d1df965a815478a9e5))
* **mise:** update tool lefthook (2.1.15 → 2.1.16) ([#136](https://github.com/home-operations/drm-exporter/issues/136)) ([c557e1f](https://github.com/home-operations/drm-exporter/commit/c557e1f10e633e7b81c8ef288a4b1d0000186d2e))
* **mise:** update tool lefthook (2.1.16 → 2.1.17) ([#137](https://github.com/home-operations/drm-exporter/issues/137)) ([322ff9e](https://github.com/home-operations/drm-exporter/commit/322ff9ec83be5345f9e9026d3cd96ddb4fb5c608))
* **mise:** update tool lefthook (2.1.17 → 2.2.0) ([#144](https://github.com/home-operations/drm-exporter/issues/144)) ([d746e73](https://github.com/home-operations/drm-exporter/commit/d746e73e460c87dba3950700e7367369c695246b))
* **mise:** update tool lefthook (2.2.0 → 2.2.1) ([#145](https://github.com/home-operations/drm-exporter/issues/145)) ([76a07ad](https://github.com/home-operations/drm-exporter/commit/76a07ad4e4bcc0d93c4cf0692fdefbdcd8de031d))
* **mise:** update tool lefthook (2.2.1 → 2.2.2) ([#152](https://github.com/home-operations/drm-exporter/issues/152)) ([2b70340](https://github.com/home-operations/drm-exporter/commit/2b703406271420634903c428e033f4d2bdb74a8b))
* **mise:** update tool oxfmt (0.68.0 → 0.69.0) ([#125](https://github.com/home-operations/drm-exporter/issues/125)) ([18047f9](https://github.com/home-operations/drm-exporter/commit/18047f93d9e356895115ec14e742c12e54da88ea))
* **mise:** update tool oxfmt (0.69.0 → 0.70.0) ([#127](https://github.com/home-operations/drm-exporter/issues/127)) ([be6b922](https://github.com/home-operations/drm-exporter/commit/be6b922a3f46a16eed078da7108d6d9184796565))
* **mise:** update tool oxfmt (0.70.0 → 0.71.0) ([#129](https://github.com/home-operations/drm-exporter/issues/129)) ([2c20f80](https://github.com/home-operations/drm-exporter/commit/2c20f80a90e8739ab4721a7f75afe920262cf2e9))
* **mise:** update tool oxfmt (0.71.0 → 0.72.0) ([#140](https://github.com/home-operations/drm-exporter/issues/140)) ([29d0ddd](https://github.com/home-operations/drm-exporter/commit/29d0ddd6a1d9b194d5833a5900ff71d6beb8bbb2))
* **mise:** update tool rust (1.98.1 → 1.99.0) ([#141](https://github.com/home-operations/drm-exporter/issues/141)) ([d166f4b](https://github.com/home-operations/drm-exporter/commit/d166f4b25999edb7c0de6447f72c77789c622656))
* **mise:** update tool yq (4.53.6 → 4.54.1) ([#132](https://github.com/home-operations/drm-exporter/issues/132)) ([9d9107b](https://github.com/home-operations/drm-exporter/commit/9d9107b32f8892d6aea208bec688cdf342be5f4f))
* **mise:** upgrade lockfile to format revision 3 ([e25ef80](https://github.com/home-operations/drm-exporter/commit/e25ef8052789ef21890470c3fc8c86d8182575e7))
* **rust:** lock file maintenance crate (cargo) ([#128](https://github.com/home-operations/drm-exporter/issues/128)) ([bc41ce1](https://github.com/home-operations/drm-exporter/commit/bc41ce1dcf8d7b8e33c1618650428ad7e010a389))

## [0.3.4](https://github.com/home-operations/drm-exporter/compare/0.3.3...0.3.4) (2026-09-20)


### Features

* **container:** update image mirror.gcr.io/curlimages/curl (8.21.0 → 8.22.0) ([#107](https://github.com/home-operations/drm-exporter/issues/107)) ([1f9dc44](https://github.com/home-operations/drm-exporter/commit/1f9dc443f38fb42f4a27e24921d908459b0016ce))
* **rust:** update opentelemetry-rust monorepo (0.32.0 → 0.33.0) ([#121](https://github.com/home-operations/drm-exporter/issues/121)) ([55ef5ab](https://github.com/home-operations/drm-exporter/commit/55ef5abdb074bbd759c02b03059d7d366c28a6b6))


### Bug Fixes

* **chart:** keep the env example out of the extraEnv schema description ([#96](https://github.com/home-operations/drm-exporter/issues/96)) ([9545c45](https://github.com/home-operations/drm-exporter/commit/9545c451d26472e79153105b6de20bd93043ee8b))
* **chart:** stop pinning the bind address to 0.0.0.0 ([#124](https://github.com/home-operations/drm-exporter/issues/124)) ([7e3b408](https://github.com/home-operations/drm-exporter/commit/7e3b4082c04578337a6e7460a28fd2aa9fdcb82f))
* **ci:** fail the merge gate on cancelled jobs ([#77](https://github.com/home-operations/drm-exporter/issues/77)) ([fd4503a](https://github.com/home-operations/drm-exporter/commit/fd4503a71f0c288ca08e4553fd6a6217eac187ab))
* **deps:** update h2 to 0.4.19 for RUSTSEC-2026-0258 ([#102](https://github.com/home-operations/drm-exporter/issues/102)) ([0517dc7](https://github.com/home-operations/drm-exporter/commit/0517dc70f5eb6d6bd2b6ceafbea936a67bf8b7cd))
* **rust:** update crate clap (4.6.5 → 4.6.6) ([#80](https://github.com/home-operations/drm-exporter/issues/80)) ([6566d7d](https://github.com/home-operations/drm-exporter/commit/6566d7dbaa493c6c208ad40735e58b95f4ac1859))
* **rust:** update crate clap (4.6.6 → 4.6.7) ([#115](https://github.com/home-operations/drm-exporter/issues/115)) ([acd5ced](https://github.com/home-operations/drm-exporter/commit/acd5ced0f78240874a62dc60147eb6e55543de6b))


### Continuous Integration

* **github-action:** Update action docker/github-builder (v1.14.0 → v1.15.0) ([#76](https://github.com/home-operations/drm-exporter/issues/76)) ([931d92b](https://github.com/home-operations/drm-exporter/commit/931d92bd6668fec42e47a539f5c31c303e9326ad))
* **github-action:** Update action docker/github-builder (v1.15.0 → v1.16.0) ([#90](https://github.com/home-operations/drm-exporter/issues/90)) ([f8ef9a9](https://github.com/home-operations/drm-exporter/commit/f8ef9a9fe823670aa2ec1e66ea754a06bd48a557))
* **github-action:** Update action docker/login-action (v4.5.1 → v4.5.2) ([#79](https://github.com/home-operations/drm-exporter/issues/79)) ([cd6606a](https://github.com/home-operations/drm-exporter/commit/cd6606a648a33480117ae03f3b56fae71fcc7484))
* **github-action:** Update action docker/login-action (v4.5.2 → v4.6.0) ([#83](https://github.com/home-operations/drm-exporter/issues/83)) ([0da4e61](https://github.com/home-operations/drm-exporter/commit/0da4e61d3a175e86bbf88d77fa2a307aae41d54c))
* **github-action:** Update action home-operations/.github/actions/workflow-lint (v1.0.2 → v1.0.3) ([#87](https://github.com/home-operations/drm-exporter/issues/87)) ([74ed17e](https://github.com/home-operations/drm-exporter/commit/74ed17e3ef6c6bcea004cd7df1fc98a251091c2c))
* **github-action:** Update action home-operations/.github/actions/workflow-lint (v1.0.3 → v1.0.4) ([#120](https://github.com/home-operations/drm-exporter/issues/120)) ([cbb1ab6](https://github.com/home-operations/drm-exporter/commit/cbb1ab672f3a5ae272ed2f78cc1c434e90ad87c9))
* **github-action:** Update action jdx/mise-action (v4.2.3 → v4.2.4) ([#88](https://github.com/home-operations/drm-exporter/issues/88)) ([a5da76c](https://github.com/home-operations/drm-exporter/commit/a5da76c7ef4896ebd59e86bee0c5a9410ee45e2c))
* **github-action:** Update action Swatinem/rust-cache (v2.9.1 → v2.9.2) ([#92](https://github.com/home-operations/drm-exporter/issues/92)) ([cc3b601](https://github.com/home-operations/drm-exporter/commit/cc3b6017db5269a1a326b9c39ea56c9af650b014))
* **github-action:** update workflow-lint action (1.0.0 → v1.0.2) ([#85](https://github.com/home-operations/drm-exporter/issues/85)) ([426a892](https://github.com/home-operations/drm-exporter/commit/426a8928174ca88ae61977be484d019ee27b449e))


### Miscellaneous Chores

* **github-action:** update action codecov/codecov-action (v7.0.0 → v7.1.0) ([#118](https://github.com/home-operations/drm-exporter/issues/118)) ([989b58f](https://github.com/home-operations/drm-exporter/commit/989b58f9e7b314b9ae43b16793761beca766700f))
* **github-action:** update action codecov/codecov-action (v7.1.0 → v7.1.1) ([#122](https://github.com/home-operations/drm-exporter/issues/122)) ([cd6ac9e](https://github.com/home-operations/drm-exporter/commit/cd6ac9e2744adbeb03f00cf706a7d7c368ae5b79))
* **github-action:** update action docker/github-builder (v1.16.0 → v1.17.0) ([#101](https://github.com/home-operations/drm-exporter/issues/101)) ([a46bf28](https://github.com/home-operations/drm-exporter/commit/a46bf2855b5d961e4358d2cbc2ed2e37b39f29ce))
* **github-action:** update action jdx/mise-action (v4.2.4 → v4.2.5) ([#94](https://github.com/home-operations/drm-exporter/issues/94)) ([1bb06e3](https://github.com/home-operations/drm-exporter/commit/1bb06e3af8acd25ddb112575eb558d7b28874d3c))
* **github-action:** update action jdx/mise-action (v4.2.5 → v4.3.0) ([#105](https://github.com/home-operations/drm-exporter/issues/105)) ([cb0de87](https://github.com/home-operations/drm-exporter/commit/cb0de87e4b3fb4d9b775899eb38051dd500544d3))
* **github-action:** update action ubuntu (24.04 → 26.04) ([#119](https://github.com/home-operations/drm-exporter/issues/119)) ([7a2717d](https://github.com/home-operations/drm-exporter/commit/7a2717dea380bacf534a2ef8515d8eebd97dbd42))
* **mise:** prune lockfile to used platforms ([#86](https://github.com/home-operations/drm-exporter/issues/86)) ([637b367](https://github.com/home-operations/drm-exporter/commit/637b3676796bfd1084e6ede802c8888567840c20))
* **mise:** update mise tools ([#100](https://github.com/home-operations/drm-exporter/issues/100)) ([aec4be6](https://github.com/home-operations/drm-exporter/commit/aec4be6e9c8387760d2d43d380fa2153b11bf143))
* **mise:** update mise tools ([#97](https://github.com/home-operations/drm-exporter/issues/97)) ([9ed98fe](https://github.com/home-operations/drm-exporter/commit/9ed98fe175ff0f812533f6ffccdfac54599f03e4))
* **mise:** update tool aqua:dadav/helm-schema (0.23.4 → 0.23.5) ([#103](https://github.com/home-operations/drm-exporter/issues/103)) ([2d277ce](https://github.com/home-operations/drm-exporter/commit/2d277cee2a1ee36f168fd51a0b52c7b2f35977e3))
* **mise:** update tool aqua:taiki-e/cargo-llvm-cov (0.9.0 → 0.9.1) ([#111](https://github.com/home-operations/drm-exporter/issues/111)) ([151f659](https://github.com/home-operations/drm-exporter/commit/151f659cc9137b765d6fb137e94518d9002770b8))
* **mise:** Update tool cosign (3.1.2 → 3.1.3) ([#91](https://github.com/home-operations/drm-exporter/issues/91)) ([f8bd86e](https://github.com/home-operations/drm-exporter/commit/f8bd86ed2b1bcdf1db00b2474ba7b6fd80368eae))
* **mise:** update tool helm (4.2.3 → 4.2.4) ([#95](https://github.com/home-operations/drm-exporter/issues/95)) ([78f58a5](https://github.com/home-operations/drm-exporter/commit/78f58a520fae10b51d5cdb04f2d2ec22366476d7))
* **mise:** update tool helm (4.2.4 → 4.3.0) ([#114](https://github.com/home-operations/drm-exporter/issues/114)) ([86d2f6f](https://github.com/home-operations/drm-exporter/commit/86d2f6f8e8764a021053cae44da2ef37ade7b0b1))
* **mise:** update tool lefthook (2.1.11 → 2.1.12) ([#106](https://github.com/home-operations/drm-exporter/issues/106)) ([2db4ba7](https://github.com/home-operations/drm-exporter/commit/2db4ba7af288e4641c17468d76edc1c1c417bd72))
* **mise:** update tool lefthook (2.1.12 → 2.1.14) ([#116](https://github.com/home-operations/drm-exporter/issues/116)) ([2f66f96](https://github.com/home-operations/drm-exporter/commit/2f66f96c9276a9949ee5f070e74fd7f4315ef990))
* **mise:** Update tool oxfmt (0.61.0 → 0.62.0) ([#89](https://github.com/home-operations/drm-exporter/issues/89)) ([5858583](https://github.com/home-operations/drm-exporter/commit/58585834b04bfb30f04cbbfb8b0413ed51bf8ee3))
* **mise:** Update tool oxfmt (0.62.0 → 0.63.0) ([#93](https://github.com/home-operations/drm-exporter/issues/93)) ([63250c0](https://github.com/home-operations/drm-exporter/commit/63250c01d82edb44dc4c572dd8b95e57f297eb4c))
* **mise:** update tool oxfmt (0.64.0 → 0.65.0) ([#104](https://github.com/home-operations/drm-exporter/issues/104)) ([7cf0594](https://github.com/home-operations/drm-exporter/commit/7cf0594d705ab91d668a2b471ae6416f1c807779))
* **mise:** update tool oxfmt (0.65.0 → 0.66.0) ([#109](https://github.com/home-operations/drm-exporter/issues/109)) ([995e895](https://github.com/home-operations/drm-exporter/commit/995e895558d695cdc71124ee33d8b35b681bf6d3))
* **mise:** update tool oxfmt (0.66.0 → 0.67.0) ([#112](https://github.com/home-operations/drm-exporter/issues/112)) ([50fc318](https://github.com/home-operations/drm-exporter/commit/50fc3183c41e935f70b2f09449671ed5115e7ac2))
* **mise:** update tool oxfmt (0.67.0 → 0.68.0) ([#117](https://github.com/home-operations/drm-exporter/issues/117)) ([1985a4f](https://github.com/home-operations/drm-exporter/commit/1985a4f3fa951f9ce09ec9a8f29b92590a466035))
* **mise:** update tool rust (1.97.1 → 1.98.0) ([#99](https://github.com/home-operations/drm-exporter/issues/99)) ([ca31e1c](https://github.com/home-operations/drm-exporter/commit/ca31e1c330dd11230fc638ebe58d8bfe7e852ccd))
* **mise:** update tool rust (1.98.0 → 1.98.1) ([#110](https://github.com/home-operations/drm-exporter/issues/110)) ([9db292e](https://github.com/home-operations/drm-exporter/commit/9db292e50e7bc3feff7ffd6f52ca29457d66ffa7))
* **mise:** update tool yq (4.53.3 → 4.53.4) ([#98](https://github.com/home-operations/drm-exporter/issues/98)) ([36b59fd](https://github.com/home-operations/drm-exporter/commit/36b59fd8446d7456a350510474d57b560111f33e))
* **mise:** Update tool zizmor (1.28.0 → 1.29.0) ([#84](https://github.com/home-operations/drm-exporter/issues/84)) ([b1a9bba](https://github.com/home-operations/drm-exporter/commit/b1a9bba4e9236d4259ef350eedf7e617ad5c82d4))
* **mise:** update tool zizmor (1.29.0 → 1.30.0) ([#108](https://github.com/home-operations/drm-exporter/issues/108)) ([e40d023](https://github.com/home-operations/drm-exporter/commit/e40d023eb7fb445548d742486a69a6181d46b4bd))
* **mise:** update tool zizmor (1.30.0 → 1.30.1) ([#113](https://github.com/home-operations/drm-exporter/issues/113)) ([9b40a3b](https://github.com/home-operations/drm-exporter/commit/9b40a3b678df1e56f649d7831688d478daf3a2c9))
* **release-please:** standardize the release pull request title pattern ([#82](https://github.com/home-operations/drm-exporter/issues/82)) ([43b1a36](https://github.com/home-operations/drm-exporter/commit/43b1a36dee38eb9f3e2c881358933bc10464a294))
* **rust:** lock file maintenance crate (cargo) ([#81](https://github.com/home-operations/drm-exporter/issues/81)) ([3c287b4](https://github.com/home-operations/drm-exporter/commit/3c287b41b284c7c880b18e911008b64244976443))

## [0.3.3](https://github.com/home-operations/drm-exporter/compare/0.3.2...0.3.3) (2026-07-28)


### Bug Fixes

* **rust:** update crate qmlib (2.2.1 → 2.2.2) ([#67](https://github.com/home-operations/drm-exporter/issues/67)) ([44df613](https://github.com/home-operations/drm-exporter/commit/44df613466e631df360f9d551b0110437dcea3c0))


### Build System

* **mise:** add actionlint and refresh the lockfile ([#68](https://github.com/home-operations/drm-exporter/issues/68)) ([cc77a8c](https://github.com/home-operations/drm-exporter/commit/cc77a8c659486ecf24677160a0c95a0a3abddcb5))


### Continuous Integration

* gate pull requests on a single Build Success check ([#66](https://github.com/home-operations/drm-exporter/issues/66)) ([6b8b370](https://github.com/home-operations/drm-exporter/commit/6b8b370c4d4ec9feef119304c9ebe42e576e9fee))
* **github-action:** Update action docker/login-action (v4.5.0 → v4.5.1) ([#72](https://github.com/home-operations/drm-exporter/issues/72)) ([e427427](https://github.com/home-operations/drm-exporter/commit/e4274274813694c188a627805e4f6989480756cc))
* **github-action:** Update action jdx/mise-action (v4.2.1 → v4.2.2) ([#71](https://github.com/home-operations/drm-exporter/issues/71)) ([e34037a](https://github.com/home-operations/drm-exporter/commit/e34037ab3dbe48289f9f1d8e425ce129b0afecae))
* **github-action:** Update action jdx/mise-action (v4.2.2 → v4.2.3) ([#74](https://github.com/home-operations/drm-exporter/issues/74)) ([bfb474f](https://github.com/home-operations/drm-exporter/commit/bfb474f5e0cacb01236089677702cdac1a712fa8))
* lint workflows with the shared composite action ([#70](https://github.com/home-operations/drm-exporter/issues/70)) ([5bb3065](https://github.com/home-operations/drm-exporter/commit/5bb3065a458f55e54155f02a6652736a3ac8b813))
* skip release-please version-bump PRs in checks ([#65](https://github.com/home-operations/drm-exporter/issues/65)) ([13e7ef3](https://github.com/home-operations/drm-exporter/commit/13e7ef33c1918b520872aeaa734d799d9cf01f8e))


### Miscellaneous Chores

* **mise:** Update tool oxfmt (0.60.0 → 0.61.0) ([#73](https://github.com/home-operations/drm-exporter/issues/73)) ([eb1624b](https://github.com/home-operations/drm-exporter/commit/eb1624b7d7ad6c16c29cfd470ada8352facaf1f8))
* standardize release-please changelog sections ([#75](https://github.com/home-operations/drm-exporter/issues/75)) ([02b30d3](https://github.com/home-operations/drm-exporter/commit/02b30d3a87fdd6e2dbb67009f2b7998bc475a9b1))

## [0.3.2](https://github.com/home-operations/drm-exporter/compare/0.3.1...0.3.2) (2026-07-25)


### Features

* **deps:** update rust crate tokio (1.52.3 → 1.53.0) ([#51](https://github.com/home-operations/drm-exporter/issues/51)) ([2646ce9](https://github.com/home-operations/drm-exporter/commit/2646ce93503d429be8bd78c60c68590c8785065b))


### Bug Fixes

* **deps:** update rust crate anyhow (1.0.103 → 1.0.104) ([#55](https://github.com/home-operations/drm-exporter/issues/55)) ([437b4aa](https://github.com/home-operations/drm-exporter/commit/437b4aa016023d2457b8d40efef48a29ecf166ef))
* **deps:** update rust crate clap (4.6.1 → 4.6.2) ([#49](https://github.com/home-operations/drm-exporter/issues/49)) ([dee47b2](https://github.com/home-operations/drm-exporter/commit/dee47b255fbb576093810342fff1d73f80c812ea))
* **deps:** update rust crate clap (4.6.2 → 4.6.3) ([#56](https://github.com/home-operations/drm-exporter/issues/56)) ([e14feba](https://github.com/home-operations/drm-exporter/commit/e14febafff69fc63bc76c4cd4dcba34dac427b96))
* **deps:** update rust crate clap (4.6.3 → 4.6.4) ([#59](https://github.com/home-operations/drm-exporter/issues/59)) ([e5734c7](https://github.com/home-operations/drm-exporter/commit/e5734c72268037e549ddbfb418bbd118b7c67e0e))
* **deps:** update rust crate tokio (1.53.0 → 1.53.1) ([#58](https://github.com/home-operations/drm-exporter/issues/58)) ([fa3ca1c](https://github.com/home-operations/drm-exporter/commit/fa3ca1ceb29cf17614b8d5509f2a06e99286eb3d))
* **helm:** stamp Chart.yaml version on release ([#64](https://github.com/home-operations/drm-exporter/issues/64)) ([8309502](https://github.com/home-operations/drm-exporter/commit/8309502ea02eb6546cdce767db9eb8d67d66749d))


### Miscellaneous Chores

* add .editorconfig from the org standard ([#57](https://github.com/home-operations/drm-exporter/issues/57)) ([f611e31](https://github.com/home-operations/drm-exporter/commit/f611e311aedb2a1b578b0eb2c4decbf90362482f))
* **github-release:** Update release helm-unittest/helm-unittest (v1.1.1 → v1.1.2) ([#63](https://github.com/home-operations/drm-exporter/issues/63)) ([43a55cf](https://github.com/home-operations/drm-exporter/commit/43a55cf0ad82334eda5f39c3b8a7de0be6865dd9))
* **mise:** Update tool cosign (3.1.1 → 3.1.2) ([#54](https://github.com/home-operations/drm-exporter/issues/54)) ([b04620e](https://github.com/home-operations/drm-exporter/commit/b04620e81b5d6aaaf1e203f34f799751cff17093))
* **mise:** Update tool oxfmt (0.59.0 → 0.60.0) ([#61](https://github.com/home-operations/drm-exporter/issues/61)) ([ba4896c](https://github.com/home-operations/drm-exporter/commit/ba4896c17b4a59f7a68013cf653bfdd756d9d47f))
* **mise:** Update tool rust (1.97.0 → 1.97.1) ([#50](https://github.com/home-operations/drm-exporter/issues/50)) ([436fdd6](https://github.com/home-operations/drm-exporter/commit/436fdd601af2a671a1d433e7b5a1be08a5b220a7))
* **mise:** Update tool zizmor (1.27.0 → 1.28.0) ([#60](https://github.com/home-operations/drm-exporter/issues/60)) ([c75e9c7](https://github.com/home-operations/drm-exporter/commit/c75e9c7925b8a07955ea0b8ecd4d981c829c90ed))

## [0.3.1](https://github.com/home-operations/drm-exporter/compare/0.3.0...0.3.1) (2026-07-14)


### Miscellaneous Chores

* **mise:** Update tool aqua:EmbarkStudios/cargo-deny (0.19.9 → 0.20.2) ([#45](https://github.com/home-operations/drm-exporter/issues/45)) ([885c7b4](https://github.com/home-operations/drm-exporter/commit/885c7b4a9a64baacfe258b28252ba929098e984b))
* **mise:** Update tool helm (4.2.2 → 4.2.3) ([#46](https://github.com/home-operations/drm-exporter/issues/46)) ([a379bb8](https://github.com/home-operations/drm-exporter/commit/a379bb8b3d5eef7b7dacd86aa0e599bb9d7444dc))
* **mise:** Update tool lefthook (2.1.9 → 2.1.10) ([#43](https://github.com/home-operations/drm-exporter/issues/43)) ([aac0f94](https://github.com/home-operations/drm-exporter/commit/aac0f94c0fd8f589f315f6f937a81112b9832d6f))
* **mise:** Update tool oxfmt (0.57.0 → 0.58.0) ([#41](https://github.com/home-operations/drm-exporter/issues/41)) ([c9a1e47](https://github.com/home-operations/drm-exporter/commit/c9a1e47367987a14eb63ee3b9cf36bb2fabf4979))
* **mise:** Update tool oxfmt (0.58.0 → 0.59.0) ([#47](https://github.com/home-operations/drm-exporter/issues/47)) ([847de01](https://github.com/home-operations/drm-exporter/commit/847de014eadf9e1c8bd18c751db044bab534bdce))
* **mise:** Update tool rust (1.96.1 → 1.97.0) ([#44](https://github.com/home-operations/drm-exporter/issues/44)) ([d489afe](https://github.com/home-operations/drm-exporter/commit/d489afe6727398aa0d434957a7894b7c2887d474))
* **mise:** Update tool zizmor (1.26.1 → 1.27.0) ([#48](https://github.com/home-operations/drm-exporter/issues/48)) ([95404e3](https://github.com/home-operations/drm-exporter/commit/95404e31e6d0273a318473991f8a804b57d15647))

## [0.3.0](https://github.com/home-operations/drm-exporter/compare/0.2.6...0.3.0) (2026-07-04)


### ⚠ BREAKING CHANGES

* adopt the /healthz + /readyz pair and a dual-stack default bind ([#39](https://github.com/home-operations/drm-exporter/issues/39))

### Features

* adopt the /healthz + /readyz pair and a dual-stack default bind ([#39](https://github.com/home-operations/drm-exporter/issues/39)) ([ef69995](https://github.com/home-operations/drm-exporter/commit/ef69995111071bddd603b4ee6ba3c106e01f6cc8))

## [0.2.6](https://github.com/home-operations/drm-exporter/compare/0.2.5...0.2.6) (2026-07-03)


### Miscellaneous Chores

* **mise:** Lock file maintenance tool ([#38](https://github.com/home-operations/drm-exporter/issues/38)) ([669c8ef](https://github.com/home-operations/drm-exporter/commit/669c8efb87a7c9408e67588bb7a81f05ed39954b))
* **mise:** Update tool oxfmt (0.56.0 → 0.57.0) ([#36](https://github.com/home-operations/drm-exporter/issues/36)) ([8c367ce](https://github.com/home-operations/drm-exporter/commit/8c367cebdc163c3da92ad93e0512d006f93e323d))
* **mise:** Update tool rust (1.96.0 → 1.96.1) ([#37](https://github.com/home-operations/drm-exporter/issues/37)) ([de36de2](https://github.com/home-operations/drm-exporter/commit/de36de2219372590d190371c72b5cca2e9328811))
* **renovate:** inherit shared chart-docs postUpgradeTasks preset ([#34](https://github.com/home-operations/drm-exporter/issues/34)) ([2eb2990](https://github.com/home-operations/drm-exporter/commit/2eb2990f7c30c6997ee9df6326713c1476ff2358))
* update .renovaterc.json5 with cargo update packageRules ([508c8e3](https://github.com/home-operations/drm-exporter/commit/508c8e37b65d7d02f0946baf6f139dc2781bcc1b))

## [0.2.5](https://github.com/home-operations/drm-exporter/compare/0.2.4...0.2.5) (2026-06-27)


### Features

* **container:** update image mirror.gcr.io/curlimages/curl (8.20.0 → 8.21.0) ([#30](https://github.com/home-operations/drm-exporter/issues/30)) ([12f8ffa](https://github.com/home-operations/drm-exporter/commit/12f8ffadc3e4c4fe0f5cd068cbb206be6777e150))


### Bug Fixes

* **deps:** update qmlib digest (799a63b → 4b0dbec) (#undefined) ([22fe84a](https://github.com/home-operations/drm-exporter/commit/22fe84a4316e012ad8c02ea9e301513894b9177a))
* **deps:** update rust crate anyhow (1.0.102 → 1.0.103) ([#31](https://github.com/home-operations/drm-exporter/issues/31)) ([7036ef4](https://github.com/home-operations/drm-exporter/commit/7036ef46289ce7c527545b1c9f5d5ea022cf6aee))


### Miscellaneous Chores

* **mise:** Update tool oxfmt (0.55.0 → 0.56.0) ([#27](https://github.com/home-operations/drm-exporter/issues/27)) ([0bf9719](https://github.com/home-operations/drm-exporter/commit/0bf9719f9812c3b71949654c5a9ac724f9042398))

## [0.2.4](https://github.com/home-operations/drm-exporter/compare/0.2.3...0.2.4) (2026-06-21)


### Bug Fixes

* **deps:** update qmlib to qmassa main (799a63b) ([#25](https://github.com/home-operations/drm-exporter/issues/25)) ([60b2cbe](https://github.com/home-operations/drm-exporter/commit/60b2cbe60eb383117354a2a27e4d102ce78ef4e5))


### Miscellaneous Chores

* **mise:** Update tool zizmor (1.25.2 → 1.26.1) ([#24](https://github.com/home-operations/drm-exporter/issues/24)) ([d107a74](https://github.com/home-operations/drm-exporter/commit/d107a74bd55cd5cd5aca89c654cf5ca99da9a6fb))

## [0.2.3](https://github.com/home-operations/drm-exporter/compare/0.2.2...0.2.3) (2026-06-18)


### Features

* **chart:** polish the GPU dashboard ([#21](https://github.com/home-operations/drm-exporter/issues/21)) ([8db0f29](https://github.com/home-operations/drm-exporter/commit/8db0f294b9611b6ffd58b1d69f72f2d3a73af069))

## [0.2.2](https://github.com/home-operations/drm-exporter/compare/0.2.1...0.2.2) (2026-06-18)


### Features

* **chart:** distinguish nodes in the Grafana dashboard ([#19](https://github.com/home-operations/drm-exporter/issues/19)) ([802313b](https://github.com/home-operations/drm-exporter/commit/802313b3253113a8f416e8e5a2d928ac0b2de961))

## [0.2.1](https://github.com/home-operations/drm-exporter/compare/0.2.0...0.2.1) (2026-06-18)


### Features

* change the default metrics port to 8081 ([#18](https://github.com/home-operations/drm-exporter/issues/18)) ([edeb6dc](https://github.com/home-operations/drm-exporter/commit/edeb6dca10a1d5255ccb12d4114487f2bd0c24b8))


### Code Refactoring

* **chart:** rename templates to .tpl ([#16](https://github.com/home-operations/drm-exporter/issues/16)) ([6de9988](https://github.com/home-operations/drm-exporter/commit/6de9988be4042bf33b8034175d4e694b5337fbf5))

## [0.2.0](https://github.com/home-operations/drm-exporter/compare/0.1.1...0.2.0) (2026-06-18)


### ⚠ BREAKING CHANGES

* **chart:** DRA ResourceClaimTemplate + require Kubernetes 1.34+ ([#13](https://github.com/home-operations/drm-exporter/issues/13))
* **github-action:** Update action actions/checkout (v6.0.3 → v7.0.0) ([#14](https://github.com/home-operations/drm-exporter/issues/14))

### Features

* **chart:** DRA ResourceClaimTemplate + require Kubernetes 1.34+ ([#13](https://github.com/home-operations/drm-exporter/issues/13)) ([5f9dfa9](https://github.com/home-operations/drm-exporter/commit/5f9dfa95d867583400fb5b873c6aabbed2b71290))


### Continuous Integration

* **github-action:** Update action actions/checkout (v6.0.3 → v7.0.0) ([#14](https://github.com/home-operations/drm-exporter/issues/14)) ([d1e9391](https://github.com/home-operations/drm-exporter/commit/d1e939138ecf1ceb0ee05c73dffcf0f239726711))

## [0.1.1](https://github.com/home-operations/drm-exporter/compare/0.1.0...0.1.1) (2026-06-18)


### Features

* **deps:** update opentelemetry crates to 0.32 ([#12](https://github.com/home-operations/drm-exporter/issues/12)) ([b5d8735](https://github.com/home-operations/drm-exporter/commit/b5d8735e223bf894d185cd8d19f50ce13d49007a))


### Documentation

* correct Talos MSR guidance (Talos ships no msr module) ([#10](https://github.com/home-operations/drm-exporter/issues/10)) ([78b226d](https://github.com/home-operations/drm-exporter/commit/78b226d15ed089e6c0c7fc204683d7b9ccf85207))


### Miscellaneous Chores

* **mise:** update tool aqua:embarkstudios/cargo-deny (0.19.8 → 0.19.9) ([#2](https://github.com/home-operations/drm-exporter/issues/2)) ([1438cb6](https://github.com/home-operations/drm-exporter/commit/1438cb656786eaa7480c1ae2ac190b67a30e0061))
* **mise:** update tool helm (4.2.1 → 4.2.2) ([#3](https://github.com/home-operations/drm-exporter/issues/3)) ([ae801ff](https://github.com/home-operations/drm-exporter/commit/ae801ff6cdf32bc56a35e56936168f0cf2e52cce))
* **mise:** update tool oxfmt (0.54.0 → 0.55.0) ([#4](https://github.com/home-operations/drm-exporter/issues/4)) ([02dc4a9](https://github.com/home-operations/drm-exporter/commit/02dc4a9069d7dd71f4d967ac694bdc11d102763b))

## 0.1.0 (2026-06-18)


### Features

* GPU metrics exporter for Intel and AMD with Helm chart ([56cfb5b](https://github.com/home-operations/drm-exporter/commit/56cfb5bbf0455f33b81df070c6c2b25c2c278321))


### Performance Improvements

* use mimalloc as the global allocator ([3b4c160](https://github.com/home-operations/drm-exporter/commit/3b4c160874bfb64503d8388bcbf8d5ab565c4bc5))


### Miscellaneous Chores

* remove images workflow ([58997be](https://github.com/home-operations/drm-exporter/commit/58997beac321ed226a22dee6f5610ce96dec0567))

## Changelog
