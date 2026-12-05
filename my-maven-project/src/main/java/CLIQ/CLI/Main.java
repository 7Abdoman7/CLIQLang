package CLIQ.CLI;

import java.io.File;

public class Main {
    public static void main(String[] args) {
        String filePath = null;
        boolean useMultiPass = false; // Multi-pass compilation flag
        boolean useAdvancedCompiler = false; // New advanced multi-pass compiler flag
        boolean vqeMode = false; // VQE mode flag

        for (int i = 0; i < args.length; i++) {
            if ("--skip-config".equals(args[i])) {
                continue;
            } else if ("--multi-pass".equals(args[i])) {
                useMultiPass = true;
            } else if ("--advanced-compiler".equals(args[i])) {
                useAdvancedCompiler = true;
                useMultiPass = true; // Advanced compiler implies multi-pass
            } else if ("--vqe".equals(args[i])) {
                vqeMode = true;
            } else {
                filePath = args[i];
            }
        }

        if (filePath == null) {
            System.err.println(ColorUtils.error("Usage: cliq <file.cliq> [--vqe]"));
            System.err.println(ColorUtils.info("  --vqe : Run in Variational Quantum Eigensolver mode"));
            System.exit(1);
        }

        File cliqFile = new File(filePath);
        if (!cliqFile.exists()) {
            System.err.println(ColorUtils.error("Error: File not found: " + cliqFile.getAbsolutePath()));
            System.exit(1);
        }

        // Read the entire circuit file content to pass to the parameter counter
        String circuitContent;
        try {
            circuitContent = new String(java.nio.file.Files.readAllBytes(cliqFile.toPath()));
        } catch (java.io.IOException e) {
            System.err.println(ColorUtils.error("Error reading circuit file: " + e.getMessage()));
            System.exit(1);
            return; // Should not be reached, but good practice
        }

        // Count parameters in the circuit
        int totalParameters = CLIQ.VQE.Utils.AdvancedParameterCounter.countParameters(circuitContent).getTotalParameters();

        // Implement the new VQE-related logic
        if (totalParameters > 0 && !vqeMode) {
            System.err.println(ColorUtils.error("Error: Circuit contains parameterized gates ('@') but --vqe flag is not used."));
            System.err.println(ColorUtils.info("Please run with '--vqe' to enable Variational Quantum Eigensolver mode."));
            System.exit(1);
        }
        if (totalParameters == 0 && vqeMode) {
            System.err.println(ColorUtils.error("Error: --vqe flag is used but no parameterized gates ('@') were found in the circuit."));
            System.err.println(ColorUtils.info("VQE mode requires at least one parameterized gate (e.g., Rx(@))."));
            System.exit(1);
        }

         // Main execution loop to handle recompile requests
        boolean shouldRestart = false;
        do {
            shouldRestart = false;
            try {
                Circuit circuit = compileCircuit(cliqFile, vqeMode, useMultiPass, useAdvancedCompiler);
                CliqExecutor executor = new CliqExecutor(circuit, cliqFile.getAbsolutePath());
                
                if (vqeMode) {
                    executor.runVQESession();
                } else {
                    executor.startInteractiveSession();
                }
            } catch (Exception e) {
                // Check if this is a recompile request
                if (e instanceof RuntimeException && 
                    e.getMessage() != null && 
                    e.getMessage().startsWith("RECOMPILE_REQUEST:")) {
                    // Extract file path from the exception message
                    String recompileFilePath = e.getMessage().substring("RECOMPILE_REQUEST:".length());
                    shouldRestart = true;
                    System.out.println(ColorUtils.info("\n🔄 Restarting CLIQ with updated file...\n"));
                    continue;
                }
                System.err.println(ColorUtils.error("An error occurred: " + e.getMessage()));
                e.printStackTrace();
                System.exit(1);
            }
        } while (shouldRestart);
    }

    private static Circuit compileCircuit(File cliqFile, boolean vqeMode, boolean useMultiPass,
                                          boolean useAdvancedCompiler) throws Exception {
        if (useAdvancedCompiler) {
            System.out.println(ColorUtils.info("🚀 Advanced Multi-Pass Compiler Mode"));
            AdvancedMultiPassCompiler.CompilerConfig compilerConfig = new AdvancedMultiPassCompiler.CompilerConfig();
            AdvancedMultiPassCompiler.CompiledCircuit compiled =
                    new AdvancedMultiPassCompiler(cliqFile, compilerConfig).compile();
            return new Circuit(compiled.operations, compiled.customMatrices, compiled.qubitCount);
        }

        if (useMultiPass) {
            System.out.println(ColorUtils.info("🚀 Multi-Pass Compiler Mode"));
            return new MultiPassCompiler(cliqFile).compile();
        }

        CliqParser parser = new CliqParser(cliqFile, vqeMode);
        return parser.parse();
    }
}
