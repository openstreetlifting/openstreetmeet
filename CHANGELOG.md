# Changelog

## [0.1.1](https://github.com/openstreetlifting/openstreetmeet/compare/v0.1.0...v0.1.1) (2026-12-26)


### Bug Fixes

* **ci:** keep Cargo.lock in sync with releases ([#57](https://github.com/openstreetlifting/openstreetmeet/issues/57)) ([144a49d](https://github.com/openstreetlifting/openstreetmeet/commit/144a49d20266661d8722348d1dc4bc672b10ee7f))

## 0.1.0 (2026-12-26)


### Features

* **core-domain:** 1.1a add exact mass type ([#6](https://github.com/openstreetlifting/openstreetmeet/issues/6)) ([e2f27a3](https://github.com/openstreetlifting/openstreetmeet/commit/e2f27a35e48cd8dd6e7abfc74abbe28741447a20))
* **core-domain:** 1.1b add lifts, format and rules ([#7](https://github.com/openstreetlifting/openstreetmeet/issues/7)) ([8d5fd69](https://github.com/openstreetlifting/openstreetmeet/commit/8d5fd695456a758798c1e55022fdb6e02f9a1fe8))
* **core-domain:** 1.1c add the attempt event log ([#8](https://github.com/openstreetlifting/openstreetmeet/issues/8)) ([4f01b60](https://github.com/openstreetlifting/openstreetmeet/commit/4f01b60c47d969c47dba611f3a77028992880155))
* **core-domain:** 1.1d record why an attempt is a no lift ([#9](https://github.com/openstreetlifting/openstreetmeet/issues/9)) ([56992a4](https://github.com/openstreetlifting/openstreetmeet/commit/56992a432e25f15b3beec854266c7f1c85c6c264))
* **core-domain:** 1.1e compute best lifts and totals ([#10](https://github.com/openstreetlifting/openstreetmeet/issues/10)) ([db99b58](https://github.com/openstreetlifting/openstreetmeet/commit/db99b58916cd6480896572342c60a778c1be48cd))
* **core-domain:** 1.1f rank athletes by class ([#11](https://github.com/openstreetlifting/openstreetmeet/issues/11)) ([471f1f9](https://github.com/openstreetlifting/openstreetmeet/commit/471f1f9131ff2d3e4729c043f11dc7248b6cb624))
* **core-domain:** 10.1a list the plates for the belt ([#50](https://github.com/openstreetlifting/openstreetmeet/issues/50)) ([6d9dc09](https://github.com/openstreetlifting/openstreetmeet/commit/6d9dc09b3bdbff04450aac534158952433319320))
* **core-domain:** 10.1b list the plates for any lift ([#51](https://github.com/openstreetlifting/openstreetmeet/issues/51)) ([6b9b13f](https://github.com/openstreetlifting/openstreetmeet/commit/6b9b13f8af3a0aea0191c73bb677e306dc4cb4e8))
* **core-domain:** 10.1c store the inventory in the meet ([#52](https://github.com/openstreetlifting/openstreetmeet/issues/52)) ([728678c](https://github.com/openstreetlifting/openstreetmeet/commit/728678c86731500eccd01e3445b7fc757568e2b1))
* **core-domain:** 2.1a order attempts by round and load ([#14](https://github.com/openstreetlifting/openstreetmeet/issues/14)) ([f12ed97](https://github.com/openstreetlifting/openstreetmeet/commit/f12ed97b9a2d3ce28bef676692cdbc293b76316f))
* **core-domain:** 2.1b break lifting order ties ([#15](https://github.com/openstreetlifting/openstreetmeet/issues/15)) ([076e95f](https://github.com/openstreetlifting/openstreetmeet/commit/076e95f614907574b79a3f95c037ec4ae4975abf))
* **core-domain:** 2.1c order each flight apart ([#16](https://github.com/openstreetlifting/openstreetmeet/issues/16)) ([b3abf19](https://github.com/openstreetlifting/openstreetmeet/commit/b3abf19cbd93e29ea6aea12d6a0ae51f133d4f8d))
* **core-domain:** 2.1d let the table choose the current lifter ([#17](https://github.com/openstreetlifting/openstreetmeet/issues/17)) ([497b0a0](https://github.com/openstreetlifting/openstreetmeet/commit/497b0a0275d7bf52f22a32eb292b304f862cfa4b))
* **core-domain:** 3.1a check declared loads against the rules ([#19](https://github.com/openstreetlifting/openstreetmeet/issues/19)) ([c9beb21](https://github.com/openstreetlifting/openstreetmeet/commit/c9beb2175e92b96cd496a07618a64fbe779010da))
* **core-domain:** 3.1b allow smaller jumps for record attempts ([#20](https://github.com/openstreetlifting/openstreetmeet/issues/20)) ([0a614db](https://github.com/openstreetlifting/openstreetmeet/commit/0a614dbf67f0b2ba781493803e31a83b236e1bb1))
* **core-domain:** 3.1c refuse to declare a judged attempt ([#21](https://github.com/openstreetlifting/openstreetmeet/issues/21)) ([8804042](https://github.com/openstreetlifting/openstreetmeet/commit/8804042853da6af25a027017a081ce7cad5eac2d))
* **core-domain:** 3.1d keep the load from going down in a round ([#22](https://github.com/openstreetlifting/openstreetmeet/issues/22)) ([18bc6d5](https://github.com/openstreetlifting/openstreetmeet/commit/18bc6d522defe25baafe4a5b1013d270f58c1f18))
* **core-domain:** 3.1e limit how often an attempt is changed ([#23](https://github.com/openstreetlifting/openstreetmeet/issues/23)) ([fe98eb1](https://github.com/openstreetlifting/openstreetmeet/commit/fe98eb117282f428a1aab5c7c7bf7d34495fc531))
* **core-domain:** 3.1f let the head judge force a declaration ([#24](https://github.com/openstreetlifting/openstreetmeet/issues/24)) ([7dbc789](https://github.com/openstreetlifting/openstreetmeet/commit/7dbc789a918c91dbe815ca09337140251cc49c73))
* **core-domain:** 3.2a suggest the next attempt ([#25](https://github.com/openstreetlifting/openstreetmeet/issues/25)) ([d2e48e8](https://github.com/openstreetlifting/openstreetmeet/commit/d2e48e8d74ed0c12fc23ed79bbd8f07276fdb7f8))
* **core-domain:** 3.2b raise identical record attempts ([#27](https://github.com/openstreetlifting/openstreetmeet/issues/27)) ([db390e3](https://github.com/openstreetlifting/openstreetmeet/commit/db390e3d4d9bdb8b3e3621b8d23eee5ff8f12b21))
* **core-domain:** 4.1a define the weight classes of a meet ([#28](https://github.com/openstreetlifting/openstreetmeet/issues/28)) ([23c35f9](https://github.com/openstreetlifting/openstreetmeet/commit/23c35f9b8f34aa391d314ad213670987dc922b93))
* **core-domain:** 4.1b check bodyweights against the weight class ([#29](https://github.com/openstreetlifting/openstreetmeet/issues/29)) ([2071474](https://github.com/openstreetlifting/openstreetmeet/commit/2071474582bf13f8a82bb3ecaa949a62a2c8dc92))
* **core-domain:** 4.1c check athletes against their division ([#30](https://github.com/openstreetlifting/openstreetmeet/issues/30)) ([3c06af8](https://github.com/openstreetlifting/openstreetmeet/commit/3c06af8b6c492d2173d9c26231e797b9301590c5))
* **core-domain:** 4.1d leave guests and out-of-class athletes unranked ([#31](https://github.com/openstreetlifting/openstreetmeet/issues/31)) ([a7da7ee](https://github.com/openstreetlifting/openstreetmeet/commit/a7da7ee7aea088eb8b24c96b85a8040773402a63))
* **core-domain:** 5.1a break ranking ties by bodyweight ([#32](https://github.com/openstreetlifting/openstreetmeet/issues/32)) ([ebdd2ac](https://github.com/openstreetlifting/openstreetmeet/commit/ebdd2acacd8a510437acd7c162db8bade8fa690d))
* **core-domain:** 5.1b break ranking ties by first to reach the total ([#33](https://github.com/openstreetlifting/openstreetmeet/issues/33)) ([caacf14](https://github.com/openstreetlifting/openstreetmeet/commit/caacf14715a529fd340ca6f34005d122627310de))
* **core-domain:** 6.1a grant retakes ([#34](https://github.com/openstreetlifting/openstreetmeet/issues/34)) ([5a05714](https://github.com/openstreetlifting/openstreetmeet/commit/5a0571449b6b15c3bd8fbbb63a1ffc61eb400e0e))
* **core-domain:** 6.1b record appeals ([#35](https://github.com/openstreetlifting/openstreetmeet/issues/35)) ([f75ae81](https://github.com/openstreetlifting/openstreetmeet/commit/f75ae81cb0aa65c426bb0fe464dbfb774cacbd34))
* **core-domain:** 6.1c let the jury override a judgment ([#36](https://github.com/openstreetlifting/openstreetmeet/issues/36)) ([b325891](https://github.com/openstreetlifting/openstreetmeet/commit/b32589103d0e6d7d7b885f73954293570588a846))
* **core-domain:** 7.1 log rule changes after the start ([#37](https://github.com/openstreetlifting/openstreetmeet/issues/37)) ([d302305](https://github.com/openstreetlifting/openstreetmeet/commit/d302305f6d03451d3dc6a2d8331d4cca9f757f33))
* **core-domain:** 8.1a add the FinalRep 2027.1 preset ([#38](https://github.com/openstreetlifting/openstreetmeet/issues/38)) ([cc1ca36](https://github.com/openstreetlifting/openstreetmeet/commit/cc1ca3648cd1b2e2559a22ff5ee026df370aae5e))
* **core-domain:** 8.1b add the FNSL March 2026 preset ([#42](https://github.com/openstreetlifting/openstreetmeet/issues/42)) ([f567ae1](https://github.com/openstreetlifting/openstreetmeet/commit/f567ae192399c30a5ba846ce9682b1189fc494fc))
* **core-domain:** 9.1a add the RIS score ([#43](https://github.com/openstreetlifting/openstreetmeet/issues/43)) ([85377bb](https://github.com/openstreetlifting/openstreetmeet/commit/85377bbd9be41b505f48920e4517d2507850be0a))
* **core-domain:** 9.1b rank athletes across weight classes ([#44](https://github.com/openstreetlifting/openstreetmeet/issues/44)) ([467df59](https://github.com/openstreetlifting/openstreetmeet/commit/467df592192aa68ac0212dbc59b72bc901d66889))
* **core-domain:** 9.2 leave unweighed athletes unranked ([#49](https://github.com/openstreetlifting/openstreetmeet/issues/49)) ([6303094](https://github.com/openstreetlifting/openstreetmeet/commit/6303094f7dac2680843f159405f406bed09e1121))
* **spec:** domain and desktop poc ([4777c90](https://github.com/openstreetlifting/openstreetmeet/commit/4777c90aa9098902770c8ade9b721c4a51e274c1))


### Documentation

* **core-domain:** 8.1 break preset order ties by bodyweight ([#18](https://github.com/openstreetlifting/openstreetmeet/issues/18)) ([c5deedd](https://github.com/openstreetlifting/openstreetmeet/commit/c5deedd3a3a8fb112c3985abfd4eb81a18746463))
* **core-domain:** 9.2 leave unweighed athletes unranked ([#46](https://github.com/openstreetlifting/openstreetmeet/issues/46)) ([dd8c77b](https://github.com/openstreetlifting/openstreetmeet/commit/dd8c77bf4c37ed41189cc6db2d9f940fd80f60c6))
* **core-domain:** archive the core domain change ([#56](https://github.com/openstreetlifting/openstreetmeet/issues/56)) ([043ded9](https://github.com/openstreetlifting/openstreetmeet/commit/043ded925e5becdd1a98635973feedf302381420))
* **core-domain:** bring the OpenSpec changes up to date ([#13](https://github.com/openstreetlifting/openstreetmeet/issues/13)) ([4fe9bed](https://github.com/openstreetlifting/openstreetmeet/commit/4fe9bed7a88428b375c6a6f94e2f45ef8dea4bdf))
* **core-domain:** use the active voice in the API docs ([#40](https://github.com/openstreetlifting/openstreetmeet/issues/40)) ([1fd82ae](https://github.com/openstreetlifting/openstreetmeet/commit/1fd82ae972dd28e16e5916888c219308f0be29f5))
