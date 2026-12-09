# Changelog

## [0.7.4](https://github.com/luizfonseca/super/compare/super-v0.7.3...super-v0.7.4) (2026-12-09)


### Bug Fixes

* **deps:** update rust crate bollard to 0.22.0 ([#103](https://github.com/luizfonseca/super/issues/103)) ([eccf478](https://github.com/luizfonseca/super/commit/eccf478c6346e38682dd054c7476cea6e4ec4ba7))
* **deps:** update serde_json to 1.0.157 (RUSTSEC-2026-0649, RUSTSEC-2026-0650, RUSTSEC-2026-0659), and serde past its yanked release ([#109](https://github.com/luizfonseca/super/issues/109)) ([fc4304d](https://github.com/luizfonseca/super/commit/fc4304dce2a04ff77b27abdff095f3fd141f6e7a))


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * super_admin_ui bumped from 0.7.3 to 0.7.4
    * super_plugins bumped from 0.7.3 to 0.7.4
    * super_core bumped from 0.7.3 to 0.7.4
    * super_store bumped from 0.7.3 to 0.7.4
  * dev-dependencies
    * super_plugins bumped from 0.7.3 to 0.7.4
    * super_store bumped from 0.7.3 to 0.7.4

## [0.7.3](https://github.com/luizfonseca/super/compare/super-v0.7.2...super-v0.7.3) (2026-12-05)


### Bug Fixes

* **deps:** update rust crate notify to v9 ([#88](https://github.com/luizfonseca/super/issues/88)) ([cfd8dfd](https://github.com/luizfonseca/super/commit/cfd8dfdf481e458ee3afa266e7a7000df14e7bff))


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * super_admin_ui bumped from 0.7.2 to 0.7.3
    * super_plugins bumped from 0.7.2 to 0.7.3
    * super_core bumped from 0.7.2 to 0.7.3
    * super_store bumped from 0.7.2 to 0.7.3
  * dev-dependencies
    * super_plugins bumped from 0.7.2 to 0.7.3
    * super_store bumped from 0.7.2 to 0.7.3

## [0.7.2](https://github.com/luizfonseca/super/compare/super-v0.7.1...super-v0.7.2) (2026-11-25)


### Bug Fixes

* **deps:** update kube to 5.2.0 (RUSTSEC-2026-0600) ([#83](https://github.com/luizfonseca/super/issues/83)) ([863d887](https://github.com/luizfonseca/super/commit/863d887b0e752e328fedb54288aec1418d4c3ef1))


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * super_admin_ui bumped from 0.7.1 to 0.7.2
    * super_plugins bumped from 0.7.1 to 0.7.2
    * super_core bumped from 0.7.1 to 0.7.2
    * super_store bumped from 0.7.1 to 0.7.2
  * dev-dependencies
    * super_plugins bumped from 0.7.1 to 0.7.2
    * super_store bumped from 0.7.1 to 0.7.2

## [0.7.1](https://github.com/luizfonseca/super/compare/super-v0.7.0...super-v0.7.1) (2026-11-20)


### Miscellaneous Chores

* **super:** Synchronize super versions


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * super_admin_ui bumped from 0.7.0 to 0.7.1
    * super_plugins bumped from 0.7.0 to 0.7.1
    * super_core bumped from 0.7.0 to 0.7.1
    * super_store bumped from 0.7.0 to 0.7.1
  * dev-dependencies
    * super_plugins bumped from 0.7.0 to 0.7.1
    * super_store bumped from 0.7.0 to 0.7.1

## [0.7.0](https://github.com/luizfonseca/super/compare/super-v0.6.3...super-v0.7.0) (2026-11-19)


### Features

* answer 421 to HTTPS requests for another host than their handshake ([#50](https://github.com/luizfonseca/super/issues/50)) ([7840c07](https://github.com/luizfonseca/super/commit/7840c07e4f0070243dfe2b29b32d2dce9ac7037a))
* read the PROXY protocol header of trusted load balancers ([#56](https://github.com/luizfonseca/super/issues/56)) ([5a87f43](https://github.com/luizfonseca/super/commit/5a87f436e113dfb8927e8e8f4d0eee2368bfaf5f))
* **rules:** date, weekday and time conditions ([#72](https://github.com/luizfonseca/super/issues/72)) ([106fe79](https://github.com/luizfonseca/super/commit/106fe7978ca3e8ed1952912c06328148721b7420))


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * super_admin_ui bumped from 0.6.3 to 0.7.0
    * super_plugins bumped from 0.6.3 to 0.7.0
    * super_core bumped from 0.6.3 to 0.7.0
    * super_store bumped from 0.6.3 to 0.7.0
  * dev-dependencies
    * super_plugins bumped from 0.6.3 to 0.7.0
    * super_store bumped from 0.6.3 to 0.7.0

## [0.6.3](https://github.com/luizfonseca/super/compare/super-v0.6.2...super-v0.6.3) (2026-11-12)


### Bug Fixes

* **deps:** update rust crate hcl-rs to 0.20.0 ([#24](https://github.com/luizfonseca/super/issues/24)) ([6d95cd3](https://github.com/luizfonseca/super/commit/6d95cd302dc3e45b444ea975df855cfe6c91ae22))
* **deps:** update rust crate k8s-openapi to 0.29.0 ([#26](https://github.com/luizfonseca/super/issues/26)) ([09137ad](https://github.com/luizfonseca/super/commit/09137ade13fb46829f33805ae788f4713160dea9))


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * super_admin_ui bumped from 0.6.2 to 0.6.3
    * super_plugins bumped from 0.6.2 to 0.6.3
    * super_core bumped from 0.6.2 to 0.6.3
    * super_store bumped from 0.6.2 to 0.6.3
  * dev-dependencies
    * super_plugins bumped from 0.6.2 to 0.6.3
    * super_store bumped from 0.6.2 to 0.6.3

## [0.6.2](https://github.com/luizfonseca/super/compare/super-v0.6.1...super-v0.6.2) (2026-10-28)


### Performance Improvements

* response headers by value, and each backend's peer built once and shared by its requests ([5ddea19](https://github.com/luizfonseca/super/commit/5ddea19a38b91105f56dc24c16399391c341507a))


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * super_admin_ui bumped from 0.6.1 to 0.6.2
    * super_plugins bumped from 0.6.1 to 0.6.2
    * super_core bumped from 0.6.1 to 0.6.2
    * super_store bumped from 0.6.1 to 0.6.2
  * dev-dependencies
    * super_plugins bumped from 0.6.1 to 0.6.2
    * super_store bumped from 0.6.1 to 0.6.2

## [0.6.1](https://github.com/luizfonseca/super/compare/super-v0.6.0...super-v0.6.1) (2026-10-28)


### Performance Improvements

* forwarded headers shared from the connection and the request, and no names built for Connection: keep-alive ([4076771](https://github.com/luizfonseca/super/commit/407677141e32efb7fe1638492c4576bdc83033ae))
* header names in Title-Case, unless server.preserve_header_case keeps them as written ([9017540](https://github.com/luizfonseca/super/commit/90175404010cf651cb8fc4fb29db5f7213c4df32))


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * super_admin_ui bumped from 0.6.0 to 0.6.1
    * super_plugins bumped from 0.6.0 to 0.6.1
    * super_core bumped from 0.6.0 to 0.6.1
    * super_store bumped from 0.6.0 to 0.6.1
  * dev-dependencies
    * super_plugins bumped from 0.6.0 to 0.6.1
    * super_store bumped from 0.6.0 to 0.6.1

## [0.6.0](https://github.com/luizfonseca/super/compare/super-v0.5.0...super-v0.6.0) (2026-10-28)


### Features

* Super's own directory, /etc/superconfig, with Proksi's still read ([3dde9bd](https://github.com/luizfonseca/super/commit/3dde9bd3f30a279ff42210911dd1dcc9081d18a4))


### Bug Fixes

* HTTP/3 requests answered before their body ends aren't failed for their client ([89c94c4](https://github.com/luizfonseca/super/commit/89c94c44a85985acf8aea0349f52941b0f6f2f47))
* Via and Max-Forwards, as RFC 9110 requires of intermediaries ([4c88820](https://github.com/luizfonseca/super/commit/4c88820fb1b2972c2ccaa7a4dfe223d85f53f9ff))
* YAML configurations read without the unmaintained unsafe-libyaml ([b4af9bc](https://github.com/luizfonseca/super/commit/b4af9bccd1d229dfacc5fbb63629dd817d701243))


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * super_admin_ui bumped from 0.5.0 to 0.6.0
    * super_plugins bumped from 0.5.0 to 0.6.0
    * super_core bumped from 0.5.0 to 0.6.0
    * super_store bumped from 0.5.0 to 0.6.0
  * dev-dependencies
    * super_plugins bumped from 0.5.0 to 0.6.0
    * super_store bumped from 0.5.0 to 0.6.0

## [0.5.0](https://github.com/luizfonseca/super/compare/super-v0.4.0...super-v0.5.0) (2026-10-27)


### Features

* upstreams over TLS on any port, and their certificates checked ([7b4bd41](https://github.com/luizfonseca/super/commit/7b4bd414959e40ab609dc699b42d05cc82620908))


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * super_admin_ui bumped from 0.4.0 to 0.5.0
    * super_plugins bumped from 0.4.0 to 0.5.0
    * super_core bumped from 0.4.0 to 0.5.0
    * super_store bumped from 0.4.0 to 0.5.0
  * dev-dependencies
    * super_plugins bumped from 0.4.0 to 0.5.0
    * super_store bumped from 0.4.0 to 0.5.0

## [0.4.0](https://github.com/luizfonseca/super/compare/super-v0.3.2...super-v0.4.0) (2026-10-27)


### Features

* config.hcl, read before Proksi's proksi.hcl ([9056b22](https://github.com/luizfonseca/super/commit/9056b22b54d200bcc72379466f9bd6cbe643b5ba))


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * super_admin_ui bumped from 0.3.2 to 0.4.0
    * super_plugins bumped from 0.3.2 to 0.4.0
    * super_core bumped from 0.3.2 to 0.4.0
    * super_store bumped from 0.3.2 to 0.4.0
  * dev-dependencies
    * super_plugins bumped from 0.3.2 to 0.4.0
    * super_store bumped from 0.3.2 to 0.4.0

## [0.3.2](https://github.com/luizfonseca/super/compare/super-v0.3.1...super-v0.3.2) (2026-10-26)


### Bug Fixes

* proxy and upstream times in access logs and the admin ([3c08331](https://github.com/luizfonseca/super/commit/3c08331e9a3b37daf610f949044cf2a5a9815629))


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * super_admin_ui bumped from 0.3.1 to 0.3.2
    * super_plugins bumped from 0.3.1 to 0.3.2
    * super_core bumped from 0.3.1 to 0.3.2
    * super_store bumped from 0.3.1 to 0.3.2
  * dev-dependencies
    * super_plugins bumped from 0.3.1 to 0.3.2
    * super_store bumped from 0.3.1 to 0.3.2

## [0.3.1](https://github.com/luizfonseca/super/compare/super-v0.3.0...super-v0.3.1) (2026-10-26)


### Bug Fixes

* supervise only command lines that serve ([3e07d53](https://github.com/luizfonseca/super/commit/3e07d533551117aacf716680278984bdd8f4225d))


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * super_admin_ui bumped from 0.3.0 to 0.3.1
    * super_plugins bumped from 0.3.0 to 0.3.1
    * super_core bumped from 0.3.0 to 0.3.1
    * super_store bumped from 0.3.0 to 0.3.1
  * dev-dependencies
    * super_plugins bumped from 0.3.0 to 0.3.1
    * super_store bumped from 0.3.0 to 0.3.1

## [0.3.0](https://github.com/luizfonseca/super/compare/super-v0.2.0...super-v0.3.0) (2026-10-26)


### Features

* **core:** websockets over HTTP/2 (RFC 8441) ([b496a92](https://github.com/luizfonseca/super/commit/b496a92af1e91c3162e39cb20fb9b71caf8fddd8))
* HTTP/3 on the HTTPS addresses (server.http3) ([678d8d6](https://github.com/luizfonseca/super/commit/678d8d6e2de667c8724bd5c1c02a3df588cfc3a5))


### Bug Fixes

* pedantic lints of the HTTP/3 code ([03f1f01](https://github.com/luizfonseca/super/commit/03f1f0119e11f2cbfbe00cd393e0fad30c309aba))


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * super_admin_ui bumped from 0.2.0 to 0.3.0
    * super_plugins bumped from 0.2.0 to 0.3.0
    * super_core bumped from 0.2.0 to 0.3.0
    * super_store bumped from 0.2.0 to 0.3.0
  * dev-dependencies
    * super_plugins bumped from 0.2.0 to 0.3.0
    * super_store bumped from 0.2.0 to 0.3.0

## [0.2.0](https://github.com/luizfonseca/super/compare/super-v0.1.0...super-v0.2.0) (2026-10-26)


### Features

* **core:** stale-while-revalidate, revalidation, and 304s and ranges from the cache ([2c4c13b](https://github.com/luizfonseca/super/commit/2c4c13bac9b5250e15252dd04354fdd876d7ef3d))
* **core:** work_stealing = false, as Pingora's ([7ecfe50](https://github.com/luizfonseca/super/commit/7ecfe500c5b7f155a161332d29a380b86658a5d4))
* mimalloc, as an option (feature mimalloc) ([1b59f5a](https://github.com/luizfonseca/super/commit/1b59f5acfc43f0f7be0b6354935c7816e9932ba0))
* Proksi, on the hyper core ([622fedc](https://github.com/luizfonseca/super/commit/622fedcc977d90c83dbacfde38da25121c17c632))


### Bug Fixes

* **core:** upgrades and shutdowns as Pingora's ([663cf7c](https://github.com/luizfonseca/super/commit/663cf7c26c69d4b10037dfb05b4e961a1e0f591b))


### Performance Improvements

* **core:** threads borrow each other's idle connections; work_stealing off by default ([7b3329f](https://github.com/luizfonseca/super/commit/7b3329fff9195b1d010ca31f4b8855572dff18a0))
* the kernel sizes upstream connections' receive buffers ([b28702a](https://github.com/luizfonseca/super/commit/b28702a657490db3c3e57d55368cdc01b1730751))


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * super_admin_ui bumped from 0.1.0 to 0.2.0
    * super_plugins bumped from 0.1.0 to 0.2.0
    * super_core bumped from 0.1.0 to 0.2.0
    * super_store bumped from 0.1.0 to 0.2.0
  * dev-dependencies
    * super_plugins bumped from 0.1.0 to 0.2.0
    * super_store bumped from 0.1.0 to 0.2.0

## Changelog
