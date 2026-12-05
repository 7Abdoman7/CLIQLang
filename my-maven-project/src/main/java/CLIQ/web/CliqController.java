package CLIQ.web;

import CLIQ.CLI.CliqExecutor;
import org.springframework.http.HttpStatus;
import org.springframework.http.ResponseEntity;
import org.springframework.web.bind.annotation.*;

import java.io.*;
import java.nio.charset.StandardCharsets;
import java.nio.file.Files;
import java.util.HashMap;
import java.util.Map;
import java.util.concurrent.*;

@RestController
@RequestMapping("/api")
public class CliqController {

    private static final int EXECUTION_TIMEOUT_SECONDS = 10;
    private static final ExecutorService executorService =
            Executors.newFixedThreadPool(Math.max(2, Runtime.getRuntime().availableProcessors()));

    private record ExecutionResult(boolean success, String output, String error) {
    }

    @PostMapping("/execute")
    public ResponseEntity<Map<String, Object>> executeCliqCode(@RequestBody Map<String, String> request) {
        Map<String, Object> response = new HashMap<>();
        
        String code = request.get("code");
        
        if (code == null || code.trim().isEmpty()) {
            response.put("success", false);
            response.put("error", "No code provided");
            return ResponseEntity.badRequest().body(response);
        }
        
        Future<ExecutionResult> future = executorService.submit(() -> executeProgram(code));
        try {
            ExecutionResult result = future.get(EXECUTION_TIMEOUT_SECONDS, TimeUnit.SECONDS);
            if (!result.success()) {
                response.put("success", false);
                response.put("error", result.error());
                return ResponseEntity.status(HttpStatus.INTERNAL_SERVER_ERROR).body(response);
            }

            response.put("success", true);
            response.put("output", result.output());
        } catch (TimeoutException e) {
            future.cancel(true);
            response.put("success", false);
            response.put("error", "Code execution timeout (exceeded " + EXECUTION_TIMEOUT_SECONDS + " seconds)");
            return ResponseEntity.status(HttpStatus.REQUEST_TIMEOUT).body(response);
        } catch (Exception e) {
            response.put("success", false);
            response.put("error", "Execution error: " + e.getMessage());
            return ResponseEntity.status(HttpStatus.INTERNAL_SERVER_ERROR).body(response);
        }
        
        return ResponseEntity.ok(response);
    }

    private ExecutionResult executeProgram(String code) {
        File tempFile = null;
        try (ByteArrayOutputStream outputStream = new ByteArrayOutputStream();
             PrintStream printStream = new PrintStream(outputStream, true, StandardCharsets.UTF_8)) {
            tempFile = File.createTempFile("cliq_", ".cliq");
            Files.writeString(tempFile.toPath(), code, StandardCharsets.UTF_8);

            CliqExecutor executor = new CliqExecutor(tempFile, printStream, printStream);
            executor.runAll();

            return new ExecutionResult(true, outputStream.toString(StandardCharsets.UTF_8), null);
        } catch (Exception e) {
            return new ExecutionResult(false, null, formatExecutionError(e));
        } finally {
            if (tempFile != null) {
                try {
                    Files.deleteIfExists(tempFile.toPath());
                } catch (IOException ignored) {
                    // Temporary file cleanup failure should not mask execution results.
                }
            }
        }
    }

    private String formatExecutionError(Exception e) {
        if (e.getMessage() == null || e.getMessage().isBlank()) {
            return e.getClass().getSimpleName();
        }
        return e.getClass().getSimpleName() + ": " + e.getMessage();
    }
    
    @GetMapping("/health")
    public ResponseEntity<Map<String, String>> health() {
        Map<String, String> response = new HashMap<>();
        response.put("status", "OK");
        response.put("service", "CLIQ Executor API");
        return ResponseEntity.ok(response);
    }
}
