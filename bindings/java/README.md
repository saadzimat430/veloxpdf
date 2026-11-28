# Java 25 and Spring Boot

The Java library uses the Java 25 Foreign Function & Memory API to call the veloxpdf C ABI. The library has no Java runtime dependencies. The Spring Boot 4 example serves a Thymeleaf financial report with merged table cells.

The Java API targets 64-bit Linux with glibc and macOS on x86-64 or ARM64 and 64-bit Windows on x86-64. Starting with the 0.1.1 release line, the Maven JAR includes the native libraries for all five targets. VeloxPDF extracts the library for the current JVM on first use. Use JDK 25 and Maven 3.9 or newer. [Java FFM API](https://docs.oracle.com/en/java/javase/25/docs/api/java.base/java/lang/foreign/package-summary.html)

## Build and test

Run these commands from the repository root for local development against a native build. Set `JAVA_HOME` to the JDK 25 installation before invoking Maven.

```sh
cargo build --release -p veloxpdf-ffi
mvn -f bindings/java/pom.xml verify

# Linux. On macOS, use target/release/libveloxpdf_native.dylib.
VELOXPDF_LIBRARY="$PWD/target/release/libveloxpdf_native.so" \
  mvn -f bindings/java/pom.xml -Pnative-tests verify
```

```powershell
$env:VELOXPDF_LIBRARY = (Resolve-Path target/release/veloxpdf_native.dll).Path
mvn -f bindings/java/pom.xml -Pnative-tests verify
```

The `native-tests` profile runs FFM lifecycle, rendering, concurrency and native error tests plus a Spring HTTP integration test. Set `VELOXPDF_TEST_FONT` to a trusted TTF or OTF path to also exercise explicit font registration.

Maven puts the binding and Spring example JARs in their module `target` directories. Release builds populate `bindings/java/veloxpdf/native-resources` before running Maven. See the [release instructions](../../docs/releases.md).

```xml
<dependency>
    <groupId>io.github.saadzimat430</groupId>
    <artifactId>veloxpdf</artifactId>
    <version>RELEASE_VERSION</version>
</dependency>
```

Replace `RELEASE_VERSION` with the Maven version reported by the **Release artifacts** workflow.

## Java API

Launch classpath applications with `--enable-native-access=ALL-UNNAMED`. Applications using the binding JAR on the module path can grant access to `org.veloxpdf` with `--enable-native-access=org.veloxpdf`. Windows reuses the extracted DLL in the user's local application data directory. To use a custom native build, set the JVM property `-Dveloxpdf.library=/absolute/path/to/library` or the `VELOXPDF_LIBRARY` environment variable. For local JARs built without embedded binaries, VeloxPDF also supports `java.library.path`.

```java
import java.nio.file.Files;
import java.nio.file.Path;
import org.veloxpdf.PageSize;
import org.veloxpdf.VeloxPdf;

byte[] pdf = VeloxPdf.builder()
    .html("<!doctype html><h1>Bonjour!</h1><p>Hello from Java.</p>")
    .pageSize(PageSize.A4)
    .marginMm(20)
    .generate();
Files.write(Path.of("hello.pdf"), pdf);
```

Reuse a `PdfEngine` when rendering many documents. Share the engine and the immutable `PdfOptions` across calls. Close the engine after use. Closing waits for active calls and releases the native handle. Each call copies the resulting PDF into a Java `byte[]` and frees the native buffer. Native failures surface as `VeloxPdfException` with the C ABI status when available.

```java
import java.nio.file.Path;
import org.veloxpdf.PdfEngine;
import org.veloxpdf.PdfOptions;

var pages = PdfOptions.builder().marginMm(18).build();
try (var engine = PdfEngine.builder()
        .addFont(Path.of("/opt/fonts/ReportSans.ttf"))
        .maxInputBytes(1_048_576)
        .maxPages(20)
        .build()) {
    byte[] pdf = engine.render("<h1>Quarterly report</h1>", pages);
    // Write or return pdf.
}
```

The binding dispatches calls from virtual threads to platform workers so the native operation and its thread-local error stay on one OS thread. Callers using platform threads render directly.

## Spring Boot example

Start the packaged example and request the report. Set `VELOXPDF_LIBRARY` when running a local build without the bundled library. [Spring Boot 4.1.2 release](https://spring.io/blog/2026/10/23/spring-boot-4-1-2-available-now/)

```sh
"$JAVA_HOME/bin/java" --enable-native-access=ALL-UNNAMED \
  -jar bindings/java/spring-example/target/veloxpdf-spring-example-0.1.1.jar

curl --fail 'http://localhost:8080/reports/financial.pdf?customer=Atlas' -o financial-report.pdf
```

```powershell
& "$env:JAVA_HOME/bin/java.exe" --enable-native-access=ALL-UNNAMED `
  -jar bindings/java/spring-example/target/veloxpdf-spring-example-0.1.1.jar

curl.exe --fail 'http://localhost:8080/reports/financial.pdf?customer=Atlas' -o financial-report.pdf
```

The controller renders an escaped `customer` value into an HTML template and uses one shared native engine for concurrent requests. The optional font path is a server setting. Set the family to the name declared in that font file. The native resource limits also come from server settings.

| Spring property | Default |
| --- | --- |
| `veloxpdf.max-input-bytes` | `1048576` |
| `veloxpdf.max-pages` | `20` |
| `veloxpdf.font-path` | No explicit font registration |
| `veloxpdf.font-family` | `sans-serif` |

For example, pass `--veloxpdf.font-path=/opt/fonts/ReportSans.ttf --veloxpdf.font-family='Report Sans'` after the JAR path. Use a font whose license permits embedding.
