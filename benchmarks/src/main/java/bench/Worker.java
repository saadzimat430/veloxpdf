package bench;

import com.google.gson.Gson;
import java.io.*;
import java.nio.file.*;
import java.text.Normalizer;
import java.util.*;
import java.util.concurrent.*;
import java.util.regex.Pattern;
import javax.xml.parsers.DocumentBuilderFactory;
import org.apache.pdfbox.Loader;
import org.apache.pdfbox.text.PDFTextStripper;
import org.w3c.dom.Node;

public class Worker {
    static final Path fixtures = Path.of("benchmarks/target/fixtures");
    static final Gson json = new Gson();
    record Input(String html, int pages, Map<String,Integer> words) {}
    record Sample(double ms, int bytes, String error) {}
    record Output(byte[] pdf, double ms, String error) {}

    static Map<String,Integer> words(String text) {
        var result = new TreeMap<String,Integer>();
        var matcher = Pattern.compile("[\\p{L}\\p{M}\\p{N}]+").matcher(Normalizer.normalize(text, Normalizer.Form.NFKC));
        while (matcher.find()) result.merge(matcher.group(), 1, Integer::sum);
        return result;
    }
    static void collect(Node n, StringBuilder text) {
        if (n.getNodeType() == Node.TEXT_NODE) text.append(n.getNodeValue()).append(' ');
        for (var c = n.getFirstChild(); c != null; c = c.getNextSibling()) collect(c, text);
    }
    static Input load(String name, int pages) throws Exception {
        Path path = fixtures.resolve(name + ".html");
        var xml = DocumentBuilderFactory.newInstance().newDocumentBuilder().parse(path.toFile());
        var text = new StringBuilder();
        collect(xml.getElementsByTagName("body").item(0), text);
        return new Input(Files.readString(path), pages, words(text.toString()));
    }
    static void validate(byte[] pdf, Input input) throws Exception {
        try (var doc = Loader.loadPDF(pdf)) {
            if (doc.getNumberOfPages() != input.pages()) throw new IOException("pages=" + doc.getNumberOfPages());
            var got = words(new PDFTextStripper().getText(doc));
            if (!got.equals(input.words())) {
                var missing = new TreeMap<>(input.words());
                missing.entrySet().removeIf(e -> Objects.equals(e.getValue(), got.get(e.getKey())));
                throw new IOException("text mismatch " + missing.keySet().stream().limit(8).toList());
            }
        }
    }

    static Output convert(Renderer engine, Input input) {
        long start = System.nanoTime();
        try {
            byte[] pdf = engine.render(input.html());
            return new Output(pdf, (System.nanoTime()-start)/1e6, null);
        } catch (Exception e) {
            return new Output(null, (System.nanoTime()-start)/1e6, e.toString());
        }
    }

    public static void main(String[] args) throws Exception {
        var stdin = new BufferedReader(new InputStreamReader(System.in));
        int workers = Integer.parseInt(args[1]);
        var pool = Executors.newFixedThreadPool(workers);
        var engines = ThreadLocal.withInitial(() -> Renderer.open(args[0]));
        var cache = new HashMap<String,Input>();
        try {
            for (String line; (line = stdin.readLine()) != null;) {
                var cmd = line.split(" ",4);
                String name = cmd[0];
                if (!cache.containsKey(name)) cache.put(name, load(name, Integer.parseInt(cmd[1])));
                var input = cache.get(name);
                int repeats = Integer.parseInt(cmd[2]);
                var jobs = new ArrayList<Callable<List<Output>>>();
                var gate = new CyclicBarrier(workers);
                for (int w=0; w<workers; w++) jobs.add(() -> {
                    var renderer = engines.get();
                    gate.await(120, TimeUnit.SECONDS);
                    var output = new ArrayList<Output>();
                    for (int i=0; i<repeats; i++) output.add(convert(renderer,input));
                    return output;
                });
                System.out.println("READY");
                stdin.readLine();
                long start = System.nanoTime();
                var batches = pool.invokeAll(jobs);
                double elapsed = (System.nanoTime()-start)/1e9;
                System.out.println("DONE " + elapsed);
                stdin.readLine();
                var samples = new ArrayList<Sample>();
                for (var batch : batches) for (var out : batch.get()) {
                    var error = out.error();
                    if (out.pdf() != null) {
                        if (cmd.length > 3 && samples.isEmpty()) Files.write(Path.of(cmd[3]),out.pdf());
                        try { validate(out.pdf(),input); } catch (Exception e) { error = e.toString(); }
                    }
                    samples.add(new Sample(out.ms(), out.pdf()==null ? 0 : out.pdf().length, error));
                }
                System.out.println("RESULT " + json.toJson(samples));
            }
        } finally {
            var closeGate = new CyclicBarrier(workers);
            var closes = new ArrayList<Callable<Void>>();
            for (int i=0; i<workers; i++) closes.add(() -> {
                closeGate.await(10,TimeUnit.SECONDS);
                engines.get().close();
                return null;
            });
            pool.invokeAll(closes);
            pool.shutdown();
        }
    }
}
