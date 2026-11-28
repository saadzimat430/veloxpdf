package org.veloxpdf.example;

import java.net.URI;
import java.net.http.HttpClient;
import java.net.http.HttpRequest;
import java.net.http.HttpResponse;
import java.nio.charset.StandardCharsets;
import java.time.Duration;
import java.util.List;
import java.util.concurrent.TimeUnit;

import org.junit.jupiter.api.Test;
import org.junit.jupiter.api.condition.EnabledIfSystemProperty;
import org.springframework.boot.test.context.SpringBootTest;
import org.springframework.boot.test.context.SpringBootTest.WebEnvironment;
import org.springframework.boot.test.web.server.LocalServerPort;

import static org.junit.jupiter.api.Assertions.assertEquals;
import static org.junit.jupiter.api.Assertions.assertTrue;

@SpringBootTest(webEnvironment = WebEnvironment.RANDOM_PORT)
@EnabledIfSystemProperty(named = "veloxpdf.integration", matches = "true")
class ReportEndpointTest {
    @LocalServerPort
    private int port;

    @Test
    void returnsPdfsFromConcurrentThymeleafRequests() throws Exception {
        try (HttpClient http = HttpClient.newBuilder().connectTimeout(Duration.ofSeconds(5)).build()) {
            var requests = List.of("Vega", "Acme", "M%C3%A9ridien").stream()
                .map(customer -> http.sendAsync(request(customer), HttpResponse.BodyHandlers.ofByteArray()))
                .toList();
            for (var pending : requests) {
                var response = pending.get(30, TimeUnit.SECONDS);
                assertEquals(200, response.statusCode());
                assertEquals("application/pdf", response.headers().firstValue("Content-Type").orElseThrow());
                assertTrue(response.headers().firstValue("Content-Disposition").orElseThrow()
                    .contains("financial-report.pdf"));
                assertEquals("%PDF-", new String(response.body(), 0, 5, StandardCharsets.US_ASCII));
            }
        }
    }

    @Test
    void rejectsOversizedCustomerNames() throws Exception {
        try (HttpClient http = HttpClient.newBuilder().connectTimeout(Duration.ofSeconds(5)).build()) {
            var response = http.send(request("x".repeat(101)), HttpResponse.BodyHandlers.discarding());
            assertEquals(400, response.statusCode());
        }
    }

    private HttpRequest request(String customer) {
        return HttpRequest.newBuilder(URI.create("http://localhost:" + port
            + "/reports/financial.pdf?customer=" + customer)).timeout(Duration.ofSeconds(25)).build();
    }
}
