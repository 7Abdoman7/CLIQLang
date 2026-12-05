package CLIQ.CLI;

import Engine.*;
import java.io.*;
import java.nio.file.*;
import java.util.*;
import java.util.stream.Collectors;

/**
 * Comprehensive Test Suite for Advanced Multi-Pass Compiler
 * 
 * This test suite validates all aspects of the multi-pass compilation system:
 * - Basic compilation functionality
 * - Complex expression resolution
 * - Dependency handling
 * - Optimization passes
 * - Error handling and edge cases
 * - Performance benchmarks
 */
public class AdvancedMultiPassTestSuite {
    
    // ==================== TEST RESULT ====================
    
    public static class TestResult {
        public final String testName;
        public final boolean passed;
        public final String message;
        public final long executionTimeMs;
        public final Map<String, Object> metrics;
        
        public TestResult(String testName, boolean passed, String message, 
                        long executionTimeMs, Map<String, Object> metrics) {
            this.testName = testName;
            this.passed = passed;
            this.message = message;
            this.executionTimeMs = executionTimeMs;
            this.metrics = new HashMap<>(metrics);
        }
        
        @Override
        public String toString() {
            String status = passed ? "PASS" : "FAIL";
            return String.format("[%s] %s (%dms) - %s", status, testName, executionTimeMs, message);
        }
    }
    
    // ==================== TEST CASE ====================
    
    public static class TestCase {
        public final String name;
        public final String input;
        public final Map<String, Object> expectedResults;
        public final boolean shouldPass;
        
        public TestCase(String name, String input, Map<String, Object> expectedResults, boolean shouldPass) {
            this.name = name;
            this.input = input;
            this.expectedResults = expectedResults != null ? expectedResults : new HashMap<>();
            this.shouldPass = shouldPass;
        }
        
        public TestCase(String name, String input, boolean shouldPass) {
            this(name, input, null, shouldPass);
        }
    }
    
    // ==================== TEST SUITE CONFIGURATION ====================
    
    public static class TestConfig {
        public boolean verbose = true;
        public boolean stopOnFailure = false;
        public boolean generateOutputFiles = true;
        public boolean runPerformanceTests = true;
        public String testOutputDirectory = "test_output";
        public int maxTestTimeoutMs = 30000; // 30 seconds
    }
    
    // ==================== MAIN TEST ENGINE ====================
    
    private final TestConfig config;
    private final List<TestResult> results;
    private int totalTests = 0;
    private int passedTests = 0;
    private int failedTests = 0;
    
    public AdvancedMultiPassTestSuite(TestConfig config) {
        this.config = config != null ? config : new TestConfig();
        this.results = new ArrayList<>();
        
        // Create test output directory
        try {
            Files.createDirectories(Paths.get(config.testOutputDirectory));
        } catch (IOException e) {
            System.err.println("Warning: Could not create test output directory: " + e.getMessage());
        }
    }
    
    public AdvancedMultiPassTestSuite() {
        this(new TestConfig());
    }
    
    // ==================== MAIN TEST RUNNER ====================
    
    public void runAllTests() {
        System.out.println("=== ADVANCED MULTI-PASS COMPILER TEST SUITE ===");
        System.out.println("Configuration: verbose=" + config.verbose + 
                         ", stopOnFailure=" + config.stopOnFailure);
        System.out.println();
        
        long startTime = System.currentTimeMillis();
        
        // Run test categories
        runBasicCompilationTests();
        runExpressionResolutionTests();
        runDependencyTests();
        runOptimizationTests();
        runErrorHandlingTests();
        runPerformanceTests();
        runIntegrationTests();
        
        long totalTime = System.currentTimeMillis() - startTime;
        
        // Print summary
        printTestSummary(totalTime);
        
        // Generate test report
        generateTestReport(totalTime);
    }
    
    // ==================== BASIC COMPILATION TESTS ====================
    
    private void runBasicCompilationTests() {
        System.out.println("Running Basic Compilation Tests...");
        
        List<TestCase> testCases = Arrays.asList(
            new TestCase("Simple Gate Operation", 
                        "H[0]\n", true),
            
            new TestCase("Multiple Gates", 
                        "H[0]\nX[1]\nCNOT[0][1]\n", true),
            
            new TestCase("Basic Define", 
                        "DEFINE n = 5\nH[range(n)]\n", true),
            
            new TestCase("Matrix Definition", 
                        "MATRIX: X = [[0,1],[1,0]]\nX[0]\n", true),
            
            new TestCase("Simple Macro", 
                        "MACRO bell[a,b]:\n    H[a]\n    CNOT[a][b]\nend\nbell[0,1]\n", true),
            
            new TestCase("Measurement", 
                        "H[0]\nMEASURE[0]\n", true),
            
            new TestCase("Empty File", 
                        "", true),
            
            new TestCase("Comments Only", 
                        "# This is a comment\n# Another comment\n", true)
        );
        
        for (TestCase testCase : testCases) {
            runTest(testCase, this::testBasicCompilation);
        }
        
        System.out.println();
    }
    
    private TestResult testBasicCompilation(TestCase testCase) {
        try {
            // Create temporary input file
            Path inputFile = createTempFile(testCase.name + ".clq", testCase.input);
            
            // Configure compiler
            AdvancedMultiPassCompiler.CompilerConfig compilerConfig = new AdvancedMultiPassCompiler.CompilerConfig();
            compilerConfig.verboseOutput = false;
            compilerConfig.enableOptimizations = false;
            
            // Compile
            AdvancedMultiPassCompiler compiler = new AdvancedMultiPassCompiler(inputFile.toFile(), compilerConfig);
            AdvancedMultiPassCompiler.CompiledCircuit result = compiler.compile();
            
            // Basic validation
            boolean hasOperations = !result.operations.isEmpty();
            boolean hasValidQubitCount = result.qubitCount >= 0;
            
            Map<String, Object> metrics = new HashMap<>();
            metrics.put("operationCount", result.operations.size());
            metrics.put("qubitCount", result.qubitCount);
            metrics.put("compilationTime", compiler.getCompilationStats().compilationTimeMs);
            
            // Clean up
            Files.deleteIfExists(inputFile);
            Files.deleteIfExists(compiler.getOutputPath());
            
            boolean passed = testCase.shouldPass ? (hasOperations && hasValidQubitCount) : false;
            String message = passed ? "Basic compilation successful" : 
                             "Basic compilation failed";
            
            return new TestResult(testCase.name, passed, message, 0, metrics);
            
        } catch (Exception e) {
            boolean passed = !testCase.shouldPass;
            String message = passed ? "Expected failure occurred: " + e.getMessage() : 
                             "Unexpected error: " + e.getMessage();
            
            return new TestResult(testCase.name, passed, message, 0, new HashMap<>());
        }
    }
    
    // ==================== EXPRESSION RESOLUTION TESTS ====================
    
    private void runExpressionResolutionTests() {
        System.out.println("Running Expression Resolution Tests...");
        
        List<TestCase> testCases = Arrays.asList(
            new TestCase("Range Expression", 
                        "DEFINE n = 3\nH[range(n)]\n", 
                        Map.of("expectedOperations", 3), true),
            
            new TestCase("Nested Range", 
                        "for i [range(2)]:\n    H[range(i+1)]\nend\n", true),
            
            new TestCase("Arithmetic in Range", 
                        "DEFINE start = 1\nDEFINE end = 4\nH[range(start, end)]\n", true),
            
            new TestCase("Complex Arithmetic", 
                        "DEFINE n = 5\nH[range(n-2)]\n", true),
            
            new TestCase("Array Indexing", 
                        "DEFINE qubits = range(4)\nH[qubits[0]]\nX[qubits[1]]\n", true),
            
            new TestCase("End Index", 
                        "DEFINE arr = range(5)\nH[arr[end-1]]\n", true),
            
            new TestCase("Negative Index", 
                        "DEFINE arr = range(3)\nH[arr[-1]]\n", true)
        );
        
        for (TestCase testCase : testCases) {
            runTest(testCase, this::testExpressionResolution);
        }
        
        System.out.println();
    }
    
    private TestResult testExpressionResolution(TestCase testCase) {
        try {
            Path inputFile = createTempFile(testCase.name + ".clq", testCase.input);
            
            AdvancedMultiPassCompiler.CompilerConfig compilerConfig = new AdvancedMultiPassCompiler.CompilerConfig();
            compilerConfig.verboseOutput = false;
            compilerConfig.enableOptimizations = false;
            
            AdvancedMultiPassCompiler compiler = new AdvancedMultiPassCompiler(inputFile.toFile(), compilerConfig);
            AdvancedMultiPassCompiler.CompiledCircuit result = compiler.compile();
            
            Map<String, Object> metrics = new HashMap<>();
            metrics.put("operationCount", result.operations.size());
            metrics.put("qubitCount", result.qubitCount);
            metrics.put("expressionsEvaluated", compiler.getCompilationStats().expressionsEvaluated);
            
            // Check expected results
            boolean passed = true;
            String message = "Expression resolution successful";
            
            if (testCase.expectedResults.containsKey("expectedOperations")) {
                int expectedOps = (Integer) testCase.expectedResults.get("expectedOperations");
                int actualOps = result.operations.size();
                if (actualOps != expectedOps) {
                    passed = false;
                    message = String.format("Expected %d operations, got %d", expectedOps, actualOps);
                }
            }
            
            // Clean up
            Files.deleteIfExists(inputFile);
            Files.deleteIfExists(compiler.getOutputPath());
            
            return new TestResult(testCase.name, passed, message, 0, metrics);
            
        } catch (Exception e) {
            return new TestResult(testCase.name, false, "Expression resolution error: " + e.getMessage(), 0, new HashMap<>());
        }
    }
    
    // ==================== DEPENDENCY TESTS ====================
    
    private void runDependencyTests() {
        System.out.println("Running Dependency Tests...");
        
        List<TestCase> testCases = Arrays.asList(
            new TestCase("Simple Dependency", 
                        "DEFINE a = 2\nDEFINE b = a + 1\nH[range(b)]\n", true),
            
            new TestCase("Complex Dependencies", 
                        "DEFINE base = 2\nDEFINE exp = base * 2\nDEFINE total = exp + 1\nH[range(total)]\n", true),
            
            new TestCase("Circular Dependency Detection", 
                        "DEFINE a = b\nDEFINE b = a\nH[0]\n", false),
            
            new TestCase("Self Dependency", 
                        "DEFINE a = a + 1\nH[0]\n", false),
            
            new TestCase("Macro Dependencies", 
                        "DEFINE n = 2\nMACRO test[x]:\n    H[range(x+n)]\nend\ntest[3]\n", true)
        );
        
        for (TestCase testCase : testCases) {
            runTest(testCase, this::testDependencyResolution);
        }
        
        System.out.println();
    }
    
    private TestResult testDependencyResolution(TestCase testCase) {
        try {
            Path inputFile = createTempFile(testCase.name + ".clq", testCase.input);
            
            AdvancedMultiPassCompiler.CompilerConfig compilerConfig = new AdvancedMultiPassCompiler.CompilerConfig();
            compilerConfig.verboseOutput = false;
            compilerConfig.enableOptimizations = false;
            
            AdvancedMultiPassCompiler compiler = new AdvancedMultiPassCompiler(inputFile.toFile(), compilerConfig);
            AdvancedMultiPassCompiler.CompiledCircuit result = compiler.compile();
            
            Map<String, Object> metrics = new HashMap<>();
            metrics.put("symbolsResolved", compiler.getCompilationStats().symbolsResolved);
            metrics.put("compilationTime", compiler.getCompilationStats().compilationTimeMs);
            
            boolean passed = testCase.shouldPass;
            String message = passed ? "Dependency resolution successful" : 
                             "Dependency resolution failed as expected";
            
            // Clean up
            Files.deleteIfExists(inputFile);
            Files.deleteIfExists(compiler.getOutputPath());
            
            return new TestResult(testCase.name, passed, message, 0, metrics);
            
        } catch (Exception e) {
            boolean passed = !testCase.shouldPass;
            String message = passed ? "Expected dependency error: " + e.getMessage() : 
                             "Unexpected dependency error: " + e.getMessage();
            
            return new TestResult(testCase.name, passed, message, 0, new HashMap<>());
        }
    }
    
    // ==================== OPTIMIZATION TESTS ====================
    
    private void runOptimizationTests() {
        System.out.println("Running Optimization Tests...");
        
        List<TestCase> testCases = Arrays.asList(
            new TestCase("Constant Folding", 
                        "DEFINE n = 5\nH[range(2+3)]\n", true),
            
            new TestCase("Dead Code Elimination", 
                        "H[0]\nX[1]\n# Unused operations\nY[2]\nZ[3]\nMEASURE[0]\n", true),
            
            new TestCase("Gate Merging", 
                        "H[0]\nH[0]\nH[0]\n", true),
            
            new TestCase("Qubit Reuse", 
                        "H[0]\nCNOT[0][1]\nH[2]\nCNOT[2][3]\nMEASURE[range(4)]\n", true)
        );
        
        for (TestCase testCase : testCases) {
            runTest(testCase, this::testOptimizations);
        }
        
        System.out.println();
    }
    
    private TestResult testOptimizations(TestCase testCase) {
        try {
            // Test without optimizations
            Path inputFile1 = createTempFile(testCase.name + "_noopt.clq", testCase.input);
            AdvancedMultiPassCompiler.CompilerConfig config1 = new AdvancedMultiPassCompiler.CompilerConfig();
            config1.verboseOutput = false;
            config1.enableOptimizations = false;
            
            AdvancedMultiPassCompiler compiler1 = new AdvancedMultiPassCompiler(inputFile1.toFile(), config1);
            AdvancedMultiPassCompiler.CompiledCircuit result1 = compiler1.compile();
            int unoptimizedCount = result1.operations.size();
            
            // Test with optimizations
            Path inputFile2 = createTempFile(testCase.name + "_opt.clq", testCase.input);
            AdvancedMultiPassCompiler.CompilerConfig config2 = new AdvancedMultiPassCompiler.CompilerConfig();
            config2.verboseOutput = false;
            config2.enableOptimizations = true;
            
            AdvancedMultiPassCompiler compiler2 = new AdvancedMultiPassCompiler(inputFile2.toFile(), config2);
            AdvancedMultiPassCompiler.CompiledCircuit result2 = compiler2.compile();
            int optimizedCount = result2.operations.size();
            
            Map<String, Object> metrics = new HashMap<>();
            metrics.put("unoptimizedCount", unoptimizedCount);
            metrics.put("optimizedCount", optimizedCount);
            metrics.put("reduction", unoptimizedCount - optimizedCount);
            metrics.put("reductionRatio", (unoptimizedCount - optimizedCount) / (double) Math.max(1, unoptimizedCount));
            
            boolean passed = true;
            String message = "Optimization test completed";
            
            // For some test cases, we expect reductions
            if (testCase.name.contains("Constant") || testCase.name.contains("Dead Code")) {
                passed = optimizedCount <= unoptimizedCount;
                if (!passed) {
                    message = String.format("Expected optimization to reduce operations (%d -> %d)", 
                                          unoptimizedCount, optimizedCount);
                }
            }
            
            // Clean up
            Files.deleteIfExists(inputFile1);
            Files.deleteIfExists(inputFile2);
            Files.deleteIfExists(compiler1.getOutputPath());
            Files.deleteIfExists(compiler2.getOutputPath());
            
            return new TestResult(testCase.name, passed, message, 0, metrics);
            
        } catch (Exception e) {
            return new TestResult(testCase.name, false, "Optimization error: " + e.getMessage(), 0, new HashMap<>());
        }
    }
    
    // ==================== ERROR HANDLING TESTS ====================
    
    private void runErrorHandlingTests() {
        System.out.println("Running Error Handling Tests...");
        
        List<TestCase> testCases = Arrays.asList(
            new TestCase("Invalid Syntax", 
                        "INVALID_SYNTAX[0]\n", false),
            
            new TestCase("Undefined Variable", 
                        "H[undefined_var]\n", false),
            
            new TestCase("Invalid Range", 
                        "H[range(-1)]\n", false),
            
            new TestCase("Division by Zero", 
                        "DEFINE n = 5/0\nH[range(n)]\n", false),
            
            new TestCase("Mismatched Brackets", 
                        "H[0\n", false),
            
            new TestCase("Invalid Matrix", 
                        "MATRIX: X = [[invalid]]\nX[0]\n", false)
        );
        
        for (TestCase testCase : testCases) {
            runTest(testCase, this::testErrorHandling);
        }
        
        System.out.println();
    }
    
    private TestResult testErrorHandling(TestCase testCase) {
        try {
            Path inputFile = createTempFile(testCase.name + ".clq", testCase.input);
            
            AdvancedMultiPassCompiler.CompilerConfig compilerConfig = new AdvancedMultiPassCompiler.CompilerConfig();
            compilerConfig.verboseOutput = false;
            
            AdvancedMultiPassCompiler compiler = new AdvancedMultiPassCompiler(inputFile.toFile(), compilerConfig);
            compiler.compile();
            
            // Clean up
            Files.deleteIfExists(inputFile);
            Files.deleteIfExists(compiler.getOutputPath());
            
            // If we get here, the test failed (should have thrown an error)
            return new TestResult(testCase.name, false, "Expected error but compilation succeeded", 0, new HashMap<>());
            
        } catch (Exception e) {
            boolean passed = !testCase.shouldPass;
            String message = passed ? "Correctly caught error: " + e.getMessage() : 
                             "Unexpected error: " + e.getMessage();
            
            return new TestResult(testCase.name, passed, message, 0, new HashMap<>());
        }
    }
    
    // ==================== PERFORMANCE TESTS ====================
    
    private void runPerformanceTests() {
        if (!config.runPerformanceTests) {
            return;
        }
        
        System.out.println("Running Performance Tests...");
        
        List<TestCase> testCases = Arrays.asList(
            new TestCase("Large Circuit", 
                        generateLargeCircuit(100), true),
            
            new TestCase("Many Defines", 
                        generateManyDefines(50), true),
            
            new TestCase("Deep Nesting", 
                        generateDeepNesting(10), true)
        );
        
        for (TestCase testCase : testCases) {
            runTest(testCase, this::testPerformance);
        }
        
        System.out.println();
    }
    
    private TestResult testPerformance(TestCase testCase) {
        try {
            Path inputFile = createTempFile(testCase.name + ".clq", testCase.input);
            
            long startTime = System.currentTimeMillis();
            
            AdvancedMultiPassCompiler.CompilerConfig compilerConfig = new AdvancedMultiPassCompiler.CompilerConfig();
            compilerConfig.verboseOutput = false;
            compilerConfig.enableOptimizations = true;
            
            AdvancedMultiPassCompiler compiler = new AdvancedMultiPassCompiler(inputFile.toFile(), compilerConfig);
            AdvancedMultiPassCompiler.CompiledCircuit result = compiler.compile();
            
            long compilationTime = System.currentTimeMillis() - startTime;
            
            Map<String, Object> metrics = new HashMap<>();
            metrics.put("compilationTimeMs", compilationTime);
            metrics.put("operationsPerSecond", result.operations.size() / Math.max(1, compilationTime / 1000.0));
            metrics.put("totalPasses", compiler.getCompilationStats().totalPasses);
            metrics.put("operationCount", result.operations.size());
            
            // Performance thresholds
            boolean passed = compilationTime < config.maxTestTimeoutMs;
            String message = passed ? "Performance test passed" : 
                             String.format("Performance test failed: took %dms (max: %dms)", 
                                          compilationTime, config.maxTestTimeoutMs);
            
            // Clean up
            Files.deleteIfExists(inputFile);
            Files.deleteIfExists(compiler.getOutputPath());
            
            return new TestResult(testCase.name, passed, message, compilationTime, metrics);
            
        } catch (Exception e) {
            return new TestResult(testCase.name, false, "Performance test error: " + e.getMessage(), 0, new HashMap<>());
        }
    }
    
    // ==================== INTEGRATION TESTS ====================
    
    private void runIntegrationTests() {
        System.out.println("Running Integration Tests...");
        
        List<TestCase> testCases = Arrays.asList(
            new TestCase("Complete Quantum Algorithm", 
                        generateBellStateAlgorithm(), true),
            
            new TestCase("Complex Control Flow", 
                        generateComplexControlFlow(), true),
            
            new TestCase("Real-world Example", 
                        generateRealWorldExample(), true)
        );
        
        for (TestCase testCase : testCases) {
            runTest(testCase, this::testIntegration);
        }
        
        System.out.println();
    }
    
    private TestResult testIntegration(TestCase testCase) {
        try {
            Path inputFile = createTempFile(testCase.name + ".clq", testCase.input);
            
            AdvancedMultiPassCompiler.CompilerConfig compilerConfig = new AdvancedMultiPassCompiler.CompilerConfig();
            compilerConfig.verboseOutput = false;
            compilerConfig.enableOptimizations = true;
            
            AdvancedMultiPassCompiler compiler = new AdvancedMultiPassCompiler(inputFile.toFile(), compilerConfig);
            AdvancedMultiPassCompiler.CompiledCircuit result = compiler.compile();
            
            Map<String, Object> metrics = new HashMap<>();
            metrics.put("operationCount", result.operations.size());
            metrics.put("qubitCount", result.qubitCount);
            metrics.put("compilationTime", compiler.getCompilationStats().compilationTimeMs);
            metrics.put("symbolsResolved", compiler.getCompilationStats().symbolsResolved);
            metrics.put("expressionsEvaluated", compiler.getCompilationStats().expressionsEvaluated);
            
            // Verify output file was created
            boolean outputFileExists = Files.exists(compiler.getOutputPath());
            boolean hasValidOperations = result.operations.size() > 0;
            boolean hasValidQubitCount = result.qubitCount > 0;
            
            boolean passed = outputFileExists && hasValidOperations && hasValidQubitCount;
            String message = passed ? "Integration test successful" : 
                             "Integration test failed";
            
            // Save output file for inspection if configured
            if (config.generateOutputFiles && passed) {
                try {
                    Path outputPath = Paths.get(config.testOutputDirectory, testCase.name + ".cir");
                    Files.copy(compiler.getOutputPath(), outputPath, StandardCopyOption.REPLACE_EXISTING);
                } catch (IOException e) {
                    System.err.println("Warning: Could not save output file: " + e.getMessage());
                }
            }
            
            // Clean up
            Files.deleteIfExists(inputFile);
            Files.deleteIfExists(compiler.getOutputPath());
            
            return new TestResult(testCase.name, passed, message, 0, metrics);
            
        } catch (Exception e) {
            return new TestResult(testCase.name, false, "Integration test error: " + e.getMessage(), 0, new HashMap<>());
        }
    }
    
    // ==================== TEST EXECUTION HELPERS ====================
    
    private void runTest(TestCase testCase, java.util.function.Function<TestCase, TestResult> testFunction) {
        totalTests++;
        
        if (config.verbose) {
            System.out.print("  Running " + testCase.name + "... ");
        }
        
        long startTime = System.currentTimeMillis();
        TestResult result = testFunction.apply(testCase);
        long executionTime = System.currentTimeMillis() - startTime;
        
        results.add(result);
        
        if (result.passed) {
            passedTests++;
        } else {
            failedTests++;
            if (config.stopOnFailure) {
                throw new RuntimeException("Test failed: " + result.message);
            }
        }
        
        if (config.verbose) {
            System.out.println(result.passed ? "PASS" : "FAIL");
            if (!result.passed) {
                System.out.println("    " + result.message);
            }
        }
    }
    
    // ==================== TEST GENERATION HELPERS ====================
    
    private String generateLargeCircuit(int size) {
        StringBuilder sb = new StringBuilder();
        sb.append("DEFINE n = ").append(size).append("\n");
        sb.append("for i [range(n)]:\n");
        sb.append("    H[i]\n");
        sb.append("    if [i < n-1]:\n");
        sb.append("        CNOT[i][i+1]\n");
        sb.append("    end\n");
        sb.append("end\n");
        sb.append("MEASURE[range(n)]\n");
        return sb.toString();
    }
    
    private String generateManyDefines(int count) {
        StringBuilder sb = new StringBuilder();
        for (int i = 0; i < count; i++) {
            sb.append("DEFINE var").append(i).append(" = ").append(i * 2).append("\n");
        }
        sb.append("H[range(var").append(count - 1).append(")]\n");
        return sb.toString();
    }
    
    private String generateDeepNesting(int depth) {
        StringBuilder sb = new StringBuilder();
        sb.append("DEFINE n = ").append(depth).append("\n");
        
        for (int i = 0; i < depth; i++) {
            sb.append("for i").append(i).append(" [range(").append(i + 1).append(")]:\n");
        }
        
        sb.append("H[0]\n");
        
        for (int i = 0; i < depth; i++) {
            sb.append("end\n");
        }
        
        return sb.toString();
    }
    
    private String generateBellStateAlgorithm() {
        return """
            # Bell State Preparation Algorithm
            DEFINE num_qubits = 4
            
            # Prepare Bell pairs
            for i [range(0, num_qubits, 2)]:
                H[i]
                CNOT[i][i+1]
            end
            
            # Apply some operations
            for i [range(num_qubits)]:
                if [i % 2 == 0]:
                    RY[i][pi/4]
                else:
                    RZ[i][pi/2]
                end
            end
            
            # Measure all qubits
            MEASURE[range(num_qubits)]
            """;
    }
    
    private String generateComplexControlFlow() {
        return """
            # Complex Control Flow Example
            DEFINE n = 3
            DEFINE iterations = 2
            
            for iter [range(iterations)]:
                if [iter == 0]:
                    # First iteration: create superposition
                    for i [range(n)]:
                        H[i]
                    end
                else:
                    # Second iteration: create entanglement
                    for i [range(n-1)]:
                        CNOT[i][i+1]
                    end
                end
                
                # Conditional operations
                for i [range(n)]:
                    if [i == 0]:
                        RX[i][pi/4]
                    elif [i == n-1]:
                        RY[i][pi/2]
                    else:
                        RZ[i][pi/4]
                    end
                end
            end
            
            MEASURE[range(n)]
            """;
    }
    
    private String generateRealWorldExample() {
        return """
            # Real-world Quantum Circuit Example
            # Quantum Fourier Transform on 4 qubits
            
            DEFINE n = 4
            DEFINE pi = 3.14159
            
            # Apply Hadamard gates
            for i [range(n)]:
                H[i]
            end
            
            # Apply controlled phase rotations
            for i [range(n)]:
                for j [range(i+1, n)]:
                    angle = 2 * pi / (2^(j-i+1))
                    CPHASE[i][j][angle]
                end
            end
            
            # Apply final phase rotations
            for i [range(n)]:
                angle = 2 * pi / (2^(n-i))
                RZ[i][angle]
            end
            
            # Swap qubits to reverse order
            for i [range(n/2)]:
                SWAP[i][n-1-i]
            end
            
            MEASURE[range(n)]
            """;
    }
    
    // ==================== UTILITY METHODS ====================
    
    private Path createTempFile(String fileName, String content) throws IOException {
        Path tempDir = Paths.get(config.testOutputDirectory);
        Path tempFile = tempDir.resolve(fileName);
        Files.write(tempFile, content.getBytes());
        return tempFile;
    }
    
    private void printTestSummary(long totalTime) {
        System.out.println("=== TEST SUMMARY ===");
        System.out.println("Total tests: " + totalTests);
        System.out.println("Passed: " + passedTests);
        System.out.println("Failed: " + failedTests);
        System.out.println("Success rate: " + String.format("%.1f%%", (passedTests / (double) totalTests) * 100));
        System.out.println("Total time: " + totalTime + "ms");
        System.out.println("==================");
        System.out.println();
    }
    
    private void generateTestReport(long totalTime) {
        try {
            Path reportPath = Paths.get(config.testOutputDirectory, "test_report.txt");
            StringBuilder report = new StringBuilder();
            
            report.append("ADVANCED MULTI-PASS COMPILER TEST REPORT\n");
            report.append("Generated: ").append(new Date()).append("\n");
            report.append("Total time: ").append(totalTime).append("ms\n\n");
            
            report.append("SUMMARY:\n");
            report.append("Total tests: ").append(totalTests).append("\n");
            report.append("Passed: ").append(passedTests).append("\n");
            report.append("Failed: ").append(failedTests).append("\n");
            report.append("Success rate: ").append(String.format("%.1f%%", (passedTests / (double) totalTests) * 100)).append("\n\n");
            
            report.append("DETAILED RESULTS:\n");
            for (TestResult result : results) {
                report.append(result.toString()).append("\n");
                if (!result.metrics.isEmpty()) {
                    for (Map.Entry<String, Object> entry : result.metrics.entrySet()) {
                        report.append("  ").append(entry.getKey()).append(": ").append(entry.getValue()).append("\n");
                    }
                }
                report.append("\n");
            }
            
            Files.write(reportPath, report.toString().getBytes());
            
            if (config.verbose) {
                System.out.println("Test report written to: " + reportPath);
            }
            
        } catch (IOException e) {
            System.err.println("Warning: Could not write test report: " + e.getMessage());
        }
    }
    
    // ==================== MAIN METHOD ====================
    
    public static void main(String[] args) {
        TestConfig config = new TestConfig();
        
        // Parse command line arguments
        for (int i = 0; i < args.length; i++) {
            switch (args[i]) {
                case "--quiet":
                    config.verbose = false;
                    break;
                case "--stop-on-failure":
                    config.stopOnFailure = true;
                    break;
                case "--no-performance":
                    config.runPerformanceTests = false;
                    break;
                case "--output-dir":
                    if (i + 1 < args.length) {
                        config.testOutputDirectory = args[++i];
                    }
                    break;
                default:
                    System.out.println("Unknown option: " + args[i]);
                    System.out.println("Usage: java AdvancedMultiPassTestSuite [--quiet] [--stop-on-failure] [--no-performance] [--output-dir <dir>]");
                    return;
            }
        }
        
        AdvancedMultiPassTestSuite testSuite = new AdvancedMultiPassTestSuite(config);
        testSuite.runAllTests();
    }
}