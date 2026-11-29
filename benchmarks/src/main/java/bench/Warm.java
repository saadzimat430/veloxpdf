package bench;

import java.util.concurrent.TimeUnit;
import org.openjdk.jmh.annotations.*;

@State(Scope.Thread)
@BenchmarkMode(Mode.SampleTime)
@OutputTimeUnit(TimeUnit.MILLISECONDS)
@Fork(3)
@Warmup(iterations=5,time=1)
@Measurement(iterations=5,time=1)
public class Warm {
    @Param({"velox","chromium","openhtml","itext"}) public String engine;
    Renderer renderer;
    Worker.Input input;
    byte[] result;

    @Setup public void open() throws Exception {
        input = Worker.load("invoice",1);
        renderer = Renderer.open(engine);
    }
    @Benchmark public byte[] invoice() throws Exception { return result = renderer.render(input.html()); }
    @TearDown(Level.Invocation) public void validate() throws Exception { Worker.validate(result,input); }
    @TearDown public void close() { renderer.close(); }
}
