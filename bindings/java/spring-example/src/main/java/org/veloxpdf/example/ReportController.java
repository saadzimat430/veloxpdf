package org.veloxpdf.example;

import java.util.List;
import java.util.Locale;

import org.veloxpdf.PdfEngine;
import org.veloxpdf.PdfOptions;
import org.springframework.http.ContentDisposition;
import org.springframework.http.HttpHeaders;
import org.springframework.http.HttpStatus;
import org.springframework.http.MediaType;
import org.springframework.http.ResponseEntity;
import org.springframework.web.bind.annotation.GetMapping;
import org.springframework.web.bind.annotation.RequestParam;
import org.springframework.web.bind.annotation.RestController;
import org.springframework.web.server.ResponseStatusException;
import org.thymeleaf.TemplateEngine;
import org.thymeleaf.context.Context;

@RestController
public class ReportController {
    private static final PdfOptions PAGE = PdfOptions.builder().marginMm(18).build();
    private static final List<LineItem> ITEMS = List.of(
        new LineItem("Service subscriptions", "€84,000", "€91,600"),
        new LineItem("Onboarding", "€12,500", "€13,200"),
        new LineItem("Support", "€8,600", "€9,700"),
        new LineItem("Software", "€14,900", "€16,100"),
        new LineItem("Operations", "€28,100", "€30,400"));

    private final TemplateEngine templates;
    private final PdfEngine engine;
    private final ReportProperties properties;

    ReportController(TemplateEngine templates, PdfEngine engine, ReportProperties properties) {
        this.templates = templates;
        this.engine = engine;
        this.properties = properties;
    }

    @GetMapping(path = "/reports/financial.pdf", produces = MediaType.APPLICATION_PDF_VALUE)
    public ResponseEntity<byte[]> financialReport(
            @RequestParam(name = "customer", defaultValue = "Société Atlas") String customer) {
        if (customer.length() > 100) {
            throw new ResponseStatusException(HttpStatus.BAD_REQUEST, "Customer name exceeds 100 characters");
        }
        var context = new Context(Locale.ENGLISH);
        context.setVariable("customer", customer);
        context.setVariable("fontFamily", properties.fontFamily());
        context.setVariable("items", ITEMS);
        String html = templates.process("financial-report", context);

        byte[] pdf = engine.render(html, PAGE);
        return ResponseEntity.ok()
            .contentType(MediaType.APPLICATION_PDF)
            .header(HttpHeaders.CONTENT_DISPOSITION,
                ContentDisposition.inline().filename("financial-report.pdf").build().toString())
            .body(pdf);
    }

    public record LineItem(String description, String previousPeriod, String currentPeriod) {}
}
