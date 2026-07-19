# `dumbridge-iroh`

> Patched fork of [`@number0/iroh`](https://www.npmjs.com/package/@number0/iroh) for the
> dumbridge CLI. Adds `EndpointBuilder.proxyUrl`, `proxyFromEnv`, and `caExtraRootsPem`
> (HTTP(S) proxy dialing + additive CA trust for TLS-intercepting proxies).
> Base: upstream commit `66e628e` (`@number0/iroh@1.0.0`). The `dumbridge` branch carries
> the patch; `main` mirrors upstream. Consumed via the npm alias
> `"@number0/iroh": "npm:dumbridge-iroh@<version>"` — everything else is upstream, verbatim.

## Install

```sh
> npm i --save @number0/iroh
```


## Development

```sh
# debug build
> yarn build:debug

# run tests
> yarn test
```


## License

This project is licensed under either of

 * Apache License, Version 2.0, ([LICENSE-APACHE](LICENSE-APACHE) or
   http://www.apache.org/licenses/LICENSE-2.0)
 * MIT license ([LICENSE-MIT](LICENSE-MIT) or
   http://opensource.org/licenses/MIT)

at your option.

### Contribution

Unless you explicitly state otherwise, any contribution intentionally submitted
for inclusion in this project by you, as defined in the Apache-2.0 license,
shall be dual licensed as above, without any additional terms or conditions.
