# First release: the steps of the owner

Nothing here runs by itself. The owner does each step by hand.
The crate has `publish = false` and version `0.0.0`. Change them only when you decide to release.

## Before all registries

1. Run `tools/gate.sh`. Its last line must be `GATE GREEN`.
2. Set the version in `Cargo.toml`, `wasm/js/package.json` and `perl/lib/Math/RiceMath/Rounding.pm`. Commit and merge it.
3. Remove `publish = false` from `Cargo.toml` for the crate release only.

## crates.io

1. Open the crate settings on crates.io. Add a trusted publisher: repository `ricemath/ricemath-rounding`, workflow `release.yml`, environment `crates-io`.
2. Create the GitHub environment `crates-io`.
3. Push the tag `v<version>`, for example `v0.1.0`. The tag must equal `v` plus the version of `Cargo.toml`.
4. Check: `curl -s https://index.crates.io/ri/ce/ricemath-rounding` shows `"vers":"<version>"`, and `cargo add ricemath-rounding@<version>` works in a new project.

## npm

1. Remove `"private": true` from `wasm/js/package.json`.
2. On npmjs.com, add a trusted publisher for `@ricemath/rounding`: workflow `npm.yml`, environment `npm`. Create the GitHub environment `npm`.
3. Start `npm.yml` by hand first. It is a dry run.
4. Push the tag `npm-v<version>`.
5. Check: `npm view @ricemath/rounding@<version> version`, then install it in a new folder and call `load()`.

## CPAN

1. Create the GitHub environment `cpan`.
2. Start `cpan.yml` by hand first. It builds and tests the distribution and publishes nothing.
3. Push the tag `perl-v<version>`. The publish job checks the tarball. PAUSE has no OpenID Connect login and the repository stores no secret, so download the artifact `perl-dist` and upload the tarball on https://pause.perl.org.
4. Check: `https://metacpan.org/release/Math-RiceMath-Rounding` shows the version, and `cpanm Math::RiceMath::Rounding` installs it.

## Go

1. Make sure the domain `ricemath.com` answers `https://ricemath.com/rounding?go-get=1` with a `go-import` meta tag that points to the repository, with the module in the sub-directory `go`.
2. Push the tag `go/v<version>`. A module in a sub-directory needs the prefix `go/`.
3. Check: `go list -m ricemath.com/rounding@v<version>` prints the module, and `https://pkg.go.dev/ricemath.com/rounding` shows the licence.
