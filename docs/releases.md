# Release artifacts

**Release artifacts** runs on Rust implementation updates pushed to `main`, on `v` version tags, and on manual dispatch. The workflow compiles and tests on native runners for Linux x86-64 and ARM64, Windows x86-64, and macOS x86-64 and ARM64. Consult the runs for validation on each platform.

Each native workflow artifact contains a tar archive with `veloxpdf`, the shared library, C header, and dependency notices. The MSVC package also contains the C import library. A `.sha256` file accompanies each archive. Extract the outer workflow download first, then verify the inner archive SHA-256 before extracting it.

~~~sh
sha256sum -c veloxpdf-x86_64-unknown-linux-gnu.tar.gz.sha256
tar -xzf veloxpdf-x86_64-unknown-linux-gnu.tar.gz
~~~

The `veloxpdf-java-25` artifact contains the Java binding and executable Spring Boot example JARs, with `SHA256SUMS` for both. Use the native library from the matching platform package in the same workflow run. Save the native package you deploy before its Actions artifact expires. The binding setup guide covers JVM native-access flags and configuration. [Java binding guide](../bindings/java/README.md)

For a local native build and test run, use the pinned toolchain and locked dependency versions.

~~~sh
cargo test --workspace --locked
cargo build --workspace --release --locked
~~~

Run the C client smoke test to verify shared-library linkage on the current platform. [C ABI smoke test](../crates/veloxpdf-ffi/README.md)

## Maven Central

The Java binding uses `io.github.saadzimat430:veloxpdf`. Sign in to the [Central Publisher Portal](https://central.sonatype.com/) with the repository owner's GitHub account and confirm that `io.github.saadzimat430` is verified in **Namespaces**. [Namespace verification](https://central.sonatype.org/register/namespace/)

### Automatic publishing

Each qualifying push to `main` builds the native packages and runs the Java and Spring integration tests against the Linux library from that run. After the tests pass, GitHub Actions signs the Java binding and publishes it to Central. The version uses the Maven base version, workflow run number, and first 12 characters of the Rust update's commit SHA, for example `0.1.0-rust.42.0123456789ab`. The run summary reports the published coordinates. Tag pushes and manual runs build downloadable artifacts.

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

From the repository root, first build and test the full reactor against the matching native library. Then build a signed bundle for review in the Portal.

```powershell
$env:VELOXPDF_LIBRARY = (Resolve-Path target/release/veloxpdf_native.dll).Path
$env:VELOXPDF_TEST_FONT = (Resolve-Path crates/veloxpdf/assets/NotoSans.ttf).Path
mvn -B -f bindings/java/pom.xml -Pnative-tests verify
mvn -f bindings/java/pom.xml -pl veloxpdf -am -Pcentral-release clean deploy
```

Upload `bindings/java/target/central-publishing/central-bundle.zip` in **Deployments**. When validation completes, review the coordinates and click **Publish**. The bundle contains the Java binding, its parent POM, the sources and Javadoc JARs, signatures, and checksums. Distribute the platform-specific native libraries through the release artifacts above. [Central Publisher Portal guide](https://central.sonatype.org/publish/publish-portal-guide/)
