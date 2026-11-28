package org.veloxpdf.example;

import org.springframework.boot.context.properties.ConfigurationProperties;
import org.springframework.boot.context.properties.bind.DefaultValue;

@ConfigurationProperties("veloxpdf")
public record ReportProperties(@DefaultValue("1048576") long maxInputBytes,
                               @DefaultValue("20") long maxPages,
                               String fontPath,
                               @DefaultValue("sans-serif") String fontFamily) {
    public ReportProperties {
        if (!fontFamily.matches("[\\p{L}\\p{N} _.-]{1,80}")) {
            throw new IllegalArgumentException("Invalid veloxpdf font family name");
        }
    }
}
