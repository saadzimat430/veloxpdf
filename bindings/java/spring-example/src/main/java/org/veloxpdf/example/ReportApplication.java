package org.veloxpdf.example;

import java.io.IOException;
import java.nio.file.Path;

import org.veloxpdf.PdfEngine;
import org.springframework.boot.SpringApplication;
import org.springframework.boot.autoconfigure.SpringBootApplication;
import org.springframework.boot.context.properties.EnableConfigurationProperties;
import org.springframework.context.annotation.Bean;

@SpringBootApplication
@EnableConfigurationProperties(ReportProperties.class)
public class ReportApplication {
    public static void main(String[] args) {
        SpringApplication.run(ReportApplication.class, args);
    }

    @Bean(destroyMethod = "close")
    PdfEngine reportEngine(ReportProperties properties) throws IOException {
        PdfEngine.Builder builder = PdfEngine.builder()
            .maxInputBytes(properties.maxInputBytes())
            .maxPages(properties.maxPages());
        if (properties.fontPath() != null && !properties.fontPath().isBlank()) {
            builder.addFont(Path.of(properties.fontPath()));
        }
        return builder.build();
    }
}
