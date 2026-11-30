# Release artifacts

**Release artifacts** runs on Rust, Java, Node.js, Python, and release workflow updates pushed to `main`, on `v` version tags, and on manual dispatch. The workflow compiles and tests on native runners for Linux x86-64 and ARM64, Windows x86-64, and macOS x86-64 and ARM64. Consult the runs for validation on each platform.

Download `rustsec-report` from the same run as the native archives. Check
`source-commit.txt` and verify `Cargo.lock.sha256` against the lockfile inside
the native archive. The Java job also provides `java-osv-report` with the
Maven dependency scan, CycloneDX software bill of materials, and JAR
checksums. [Security policy](../SECURITY.md)

Each native workflow artifact contains a tar archive with `veloxpdf`, the shared library, C header, and dependency notices. The MSVC package also contains the C import library. A `.sha256` file accompanies each archive. Extract the outer workflow download first, then verify the inner archive SHA-256 before extracting it.

~~~sh
sha256sum -c veloxpdf-x86_64-unknown-linux-gnu.tar.gz.sha256
tar -xzf veloxpdf-x86_64-unknown-linux-gnu.tar.gz
~~~

The `veloxpdf-java-25` artifact contains the Java binding and executable Spring Boot example JARs, with `SHA256SUMS` for both. The binding JAR embeds the native libraries and dependency notices from all five packages built by the same workflow run. The binding setup guide covers JVM native-access flags and configuration. [Java binding guide](../bindings/java/README.md)

Each `veloxpdf-python-<target>` artifact contains a wheel with the shared
library and dependency notices from the matching native archive. The Python
job installs and tests the bundled wheel on the target runner.
[Python binding guide](../bindings/python/README.md)

Each `veloxpdf-npm-<target>` artifact contains a platform tarball with the
Node-API addon and dependency notices. `veloxpdf-npm-wrapper` contains the
JavaScript entry points and TypeScript declarations. The release matrix
installs and tests the wrapper and matching platform tarball on every target.

For a local native build and test run, use the pinned toolchain and locked dependency versions.

~~~sh
cargo test --workspace --locked
cargo build --workspace --release --locked
~~~

Run the C client smoke test to verify shared-library linkage on the current platform. [C ABI smoke test](../crates/veloxpdf-ffi/README.md)

## PyPI

Set the Python version in `pyproject.toml` to match the release tag, such as
`0.1.0` for `v0.1.0`. Wheels are available as workflow artifacts on pushes
to `main`, tag pushes, and manual runs. Tag pushes can also publish all five
wheels to PyPI through Trusted Publishing.

Configure a PyPI Trusted Publisher for the `veloxpdf` project using the
`saadzimat430/veloxpdf` repository, the `release.yml` workflow, and the
`pypi` environment. Create that environment in GitHub and set the repository
Actions variable `PUBLISH_PYPI` to `true` to enable the publishing job.
[PyPI Trusted Publishing](https://docs.pypi.org/trusted-publishers/using-a-publisher/)

## npm

Set `bindings/node/package.json` to the version of the coordinated release
tag. The pack step sets the exact version for all five platform packages
and pins each optional dependency to that version.

For the first release, download the six npm tarballs from a successful
`Release artifacts` run on `main` for the release commit. The npm package
can start at `0.1.0` using these artifacts. Sign in to npm and publish
the five platform tarballs first, followed by `veloxpdf-<version>.tgz`.
Use `npm publish ./<tarball>.tgz --access public` for each one.

Once the packages exist, set up a GitHub Actions trusted publisher for
`veloxpdf` and every platform package from its npm settings. Use owner
`saadzimat430`, repository `veloxpdf`, workflow `release.yml`, and
environment `npm`, with permission to run `npm publish`.
[npm Trusted Publishing](https://docs.npmjs.com/trusted-publishers/)

Create the GitHub Actions environment `npm` and set `PUBLISH_NPM=true` to
enable publishing on matching release tags. The job publishes the platform
packages first and skips any previously uploaded tarball with matching
integrity. If an upload fails partway through, rerun the publishing job
with the same artifacts.

## crates.io

The Rust library is published as `veloxpdf`. Its three downstream Blitz
packages are direct dependencies so Cargo can resolve the patched rendering
code in downstream projects. The release workflow publishes the DOM first,
then HTML and paint, then the library. The native release artifacts contain the
CLI and C ABI.

### Trusted Publishing setup

Create a GitHub Actions environment named `crates-io` in
`saadzimat430/veloxpdf`. In the **Settings → Trusted Publishing** section for
each crate, add a GitHub publisher with these values. [Trusted Publishing guide](https://crates.io/docs/trusted-publishing)

| Field | Value |
| --- | --- |
| Repository owner | `saadzimat430` |
| Repository name | `veloxpdf` |
| Workflow filename | `release.yml` |
| Environment | `crates-io` |

[veloxpdf settings](https://crates.io/crates/veloxpdf/settings) ·
[DOM settings](https://crates.io/crates/veloxpdf-blitz-dom/settings) ·
[HTML settings](https://crates.io/crates/veloxpdf-blitz-html/settings) ·
[Paint settings](https://crates.io/crates/veloxpdf-blitz-paint/settings)

GitHub Actions exchanges its OpenID Connect identity for a temporary crates.io
token at publish time.

### Releasing a new Rust version

Update the workspace version and the internal dependency versions in the root
`Cargo.toml`, then regenerate `Cargo.lock`. From the clean release checkout,
package and build all four crates together to verify the packaged manifests.

```sh
cargo package --locked -p veloxpdf-blitz-dom -p veloxpdf-blitz-html -p veloxpdf-blitz-paint -p veloxpdf
```

Push a tag that matches the workspace version, for example `v0.1.1` for
version `0.1.1`.

```sh
git tag -a v0.1.1 -m "VeloxPDF 0.1.1"
git push origin v0.1.1
```

The publishing job runs after the native build and test matrix passes. It
checks the tag and builds unpublished packages from their packaged manifests
before uploading. Rerun a failed job to resume a partial release. It skips
versions already in the index and reports newly published crates in the
workflow summary.

## Maven Central

The Java binding uses `io.github.saadzimat430:veloxpdf`. Sign in to the [Central Publisher Portal](https://central.sonatype.com/) with the repository owner's GitHub account and confirm that `io.github.saadzimat430` is verified in **Namespaces**. [Namespace verification](https://central.sonatype.org/register/namespace/)

### Automatic publishing

Each qualifying push to `main` tests automatic loading on every native target, then assembles the Java JAR and runs the Java and Spring integration tests on Linux. After the tests pass, GitHub Actions signs the Java binding and publishes it to Central. The version uses the Maven base version, workflow run number, and first 12 characters of the commit SHA, for example `0.1.1-rust.42.0123456789ab`. The run summary reports the published coordinates. Tag pushes and manual runs build downloadable artifacts.

In the GitHub repository's **Settings → Secrets and variables → Actions**, add these repository secrets:

| Secret | Value |
| --- | --- |
| `CENTRAL_USERNAME` | Central Publisher Portal user token username |
| `CENTRAL_TOKEN` | Central Publisher Portal user token password |
| `MAVEN_GPG_PRIVATE_KEY` | ASCII-armored export of the release signing key |
| `MAVEN_GPG_PASSPHRASE` | Signing key passphrase, if the key is protected |

Create an Actions variable named `MAVEN_GPG_KEY_FINGERPRINT` with the full fingerprint and make the corresponding public key available on a Sonatype-supported keyserver. GitHub Actions reads these credentials only during the publish step. [Portal token setup](https://central.sonatype.org/publish/generate-portal-token/) · [Sonatype signing instructions](https://central.sonatype.org/publish/requirements/gpg/)

With the Windows user variable set and GitHub CLI authenticated for this repository, you can send the private-key export directly to the Actions secret.

```powershell
gpg --armor --export-secret-keys $env:MAVEN_GPG_KEY_FINGERPRINT | gh secret set MAVEN_GPG_PRIVATE_KEY
```

### Manual release bundle

Use JDK 25 and Maven 3.9 or newer. Install GnuPG, select the release signing key by setting `MAVEN_GPG_KEY_FINGERPRINT`, and publish the corresponding public key to a keyserver that Central can query. [Sonatype's signing instructions](https://central.sonatype.org/publish/requirements/gpg/)

Extract the five verified native packages from the same workflow run. Copy each native library, its `OFL-NotoSans.txt`, and its `third-party` directory to `bindings/java/veloxpdf/native-resources/META-INF/veloxpdf/native/<target>/` at the repository root. Use the Rust target triple from each package name as `<target>`. The Maven release profile requires all five native libraries.

From the repository root, test automatic loading and build a signed bundle for review in the Portal.

```powershell
Remove-Item Env:VELOXPDF_LIBRARY -ErrorAction SilentlyContinue
$env:VELOXPDF_TEST_FONT = (Resolve-Path crates/veloxpdf/assets/NotoSans.ttf).Path
mvn -B -f bindings/java/pom.xml -Pnative-tests verify
mvn -f bindings/java/pom.xml -pl veloxpdf -am -Pcentral-release clean deploy
```

Upload `bindings/java/target/central-publishing/central-bundle.zip` in **Deployments**. When validation completes, review the coordinates and click **Publish**. The bundle contains the Java binding with its native libraries, its parent POM, the sources and Javadoc JARs, signatures, and checksums. [Central Publisher Portal guide](https://central.sonatype.org/publish/publish-portal-guide/)
