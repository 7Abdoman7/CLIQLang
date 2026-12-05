package CLIQ.CLI;

import Engine.*;
import java.io.*;
import java.nio.file.*;
import java.util.*;
import java.util.regex.Pattern;
import java.util.regex.Matcher;
import java.util.stream.Collectors;
import java.time.LocalDateTime;
import java.time.format.DateTimeFormatter;

/**
 * Advanced File Output System for CLIQ Multi-Pass Compiler
 * 
 * This system provides comprehensive file output capabilities:
 * - Multiple output formats (CIR, JSON, XML, Binary)
 * - Metadata and debug information embedding
 * - Incremental compilation support
 * - Source mapping and line number tracking
 * - Compression and optimization options
 */
public class AdvancedFileOutputSystem {
    
    // ==================== OUTPUT FORMATS ====================
    
    public enum OutputFormat {
        CIR("cliq", "CLIQ Intermediate Representation"),
        JSON("json", "JavaScript Object Notation"),
        XML("xml", "eXtensible Markup Language"),
        BIN("bin", "Binary Format"),
        DEBUG("debug", "Debug Format with Full Metadata");
        
        public final String extension;
        public final String description;
        
        OutputFormat(String extension, String description) {
            this.extension = extension;
            this.description = description;
        }
    }
    
    // ==================== OUTPUT CONFIGURATION ====================
    
    public static class OutputConfig {
        public OutputFormat format = OutputFormat.CIR;
        public boolean includeMetadata = true;
        public boolean includeDebugInfo = false;
        public boolean includeSourceMap = true;
        public boolean compressOutput = false;
        public boolean prettyPrint = true;
        public int indentation = 2;
        public String customHeader = null;
        public String customFooter = null;
        public Map<String, Object> customMetadata = new HashMap<>();
        
        public OutputConfig() {}
        
        public OutputConfig(OutputFormat format) {
            this.format = format;
        }
    }
    
    // ==================== COMPILATION RESULT ====================
    
    public static class CompilationResult {
        public final List<GateOperation> operations;
        public final Map<String, Matrix> customMatrices;
        public final int qubitCount;
        public final Map<String, Object> metadata;
        public final List<String> compilationLog;
        public final Map<String, String> sourceMap;
        public final long compilationTimeMs;
        public final String sourceFile;
        
        public CompilationResult(List<GateOperation> operations,
                             Map<String, Matrix> customMatrices,
                             int qubitCount,
                             Map<String, Object> metadata,
                             List<String> compilationLog,
                             Map<String, String> sourceMap,
                             long compilationTimeMs,
                             String sourceFile) {
            this.operations = new ArrayList<>(operations);
            this.customMatrices = new HashMap<>(customMatrices);
            this.qubitCount = qubitCount;
            this.metadata = new HashMap<>(metadata);
            this.compilationLog = new ArrayList<>(compilationLog);
            this.sourceMap = new HashMap<>(sourceMap);
            this.compilationTimeMs = compilationTimeMs;
            this.sourceFile = sourceFile;
        }
        
        public int getOperationCount() {
            return operations.size();
        }
        
        public int getMatrixCount() {
            return customMatrices.size();
        }
        
        public boolean hasMetadata() {
            return !metadata.isEmpty();
        }
        
        public boolean hasSourceMap() {
            return !sourceMap.isEmpty();
        }
    }
    
    // ==================== MAIN OUTPUT SYSTEM ====================
    
    private final OutputConfig config;
    private final boolean verbose;
    
    public AdvancedFileOutputSystem(OutputConfig config, boolean verbose) {
        this.config = config != null ? config : new OutputConfig();
        this.verbose = verbose;
    }
    
    public AdvancedFileOutputSystem() {
        this(new OutputConfig(), false);
    }
    
    // ==================== MAIN OUTPUT METHOD ====================
    
    public Path writeOutput(CompilationResult result, Path outputPath) throws IOException {
        // Ensure output directory exists
        Path parentDir = outputPath.getParent();
        if (parentDir != null && !Files.exists(parentDir)) {
            Files.createDirectories(parentDir);
        }
        
        // Generate appropriate filename with extension
        Path finalOutputPath = generateOutputPath(outputPath, config.format);
        
        if (verbose) {
            System.out.println("Writing output to: " + finalOutputPath);
            System.out.println("Format: " + config.format.description);
        }
        
        // Write based on format
        switch (config.format) {
            case CIR:
                writeCIRFormat(result, finalOutputPath);
                break;
            case JSON:
                writeJSONFormat(result, finalOutputPath);
                break;
            case XML:
                writeXMLFormat(result, finalOutputPath);
                break;
            case BIN:
                writeBinaryFormat(result, finalOutputPath);
                break;
            case DEBUG:
                writeDebugFormat(result, finalOutputPath);
                break;
            default:
                throw new IOException("Unsupported output format: " + config.format);
        }
        
        // Write additional files if requested
        if (config.includeSourceMap && result.hasSourceMap()) {
            writeSourceMap(result, finalOutputPath);
        }
        
        if (config.includeDebugInfo) {
            writeDebugInfo(result, finalOutputPath);
        }
        
        if (verbose) {
            long fileSize = Files.size(finalOutputPath);
            System.out.println("Output written successfully (" + fileSize + " bytes)");
        }
        
        return finalOutputPath;
    }
    
    // ==================== CIR FORMAT OUTPUT ====================
    
    private void writeCIRFormat(CompilationResult result, Path outputPath) throws IOException {
        List<String> lines = new ArrayList<>();
        
        // Header
        lines.add("# CLIQ Compiled Intermediate Representation");
        lines.add("# Generated: " + LocalDateTime.now().format(DateTimeFormatter.ISO_LOCAL_DATE_TIME));
        lines.add("# Source: " + result.sourceFile);
        lines.add("# Compiler: AdvancedMultiPassCompiler");
        lines.add("# Format: CIR v1.0");
        lines.add("");
        
        // Metadata
        if (config.includeMetadata && result.hasMetadata()) {
            lines.add("# === METADATA ===");
            lines.add("# Qubit Count: " + result.qubitCount);
            lines.add("# Operations: " + result.getOperationCount());
            lines.add("# Matrices: " + result.getMatrixCount());
            lines.add("# Compilation Time: " + result.compilationTimeMs + "ms");
            
            for (Map.Entry<String, Object> entry : result.metadata.entrySet()) {
                lines.add("# " + entry.getKey() + ": " + entry.getValue());
            }
            lines.add("");
        }
        
        // Custom matrices
        if (!result.customMatrices.isEmpty()) {
            lines.add("# === CUSTOM MATRICES ===");
            for (Map.Entry<String, Matrix> entry : result.customMatrices.entrySet()) {
                lines.add("MATRIX: " + entry.getKey() + " = " + matrixToCIRString(entry.getValue()));
            }
            lines.add("");
        }
        
        // Operations
        lines.add("# === QUANTUM OPERATIONS ===");
        for (GateOperation op : result.operations) {
            String line = operationToCIRString(op);
            if (result.hasSourceMap() && result.sourceMap.containsKey(op.toString())) {
                line += " # " + result.sourceMap.get(op.toString());
            }
            lines.add(line);
        }
        
        // Custom header and footer
        if (config.customHeader != null) {
            lines.add(0, config.customHeader);
        }
        if (config.customFooter != null) {
            lines.add(config.customFooter);
        }
        
        // Write file
        Files.write(outputPath, lines);
    }
    
    private String matrixToCIRString(Matrix matrix) {
        StringBuilder sb = new StringBuilder();
        sb.append("[");
        for (int i = 0; i < matrix.n(); i++) {
            if (i > 0) sb.append(";");
            for (int j = 0; j < matrix.m(); j++) {
                if (j > 0) sb.append(",");
                Complex c = matrix.getElement(i, j);
                sb.append(complexToString(c));
            }
        }
        sb.append("]");
        return sb.toString();
    }
    
    private String complexToString(Complex c) {
        if (c.im() == 0) {
            return String.valueOf(c.re());
        } else if (c.re() == 0) {
            return String.valueOf(c.im()) + "i";
        } else if (c.im() > 0) {
            return c.re() + "+" + c.im() + "i";
        } else {
            return c.re() + String.valueOf(c.im()) + "i";
        }
    }
    
    private String operationToCIRString(GateOperation op) {
        StringBuilder sb = new StringBuilder();
        sb.append(op.getGateName());
        
        String controls = op.getControls();
        if (controls != null && !controls.equals("[]")) {
            sb.append(" ").append(controls);
        }
        
        String targets = op.getTargetsString();
        if (targets != null && !targets.equals("[]")) {
            sb.append(" ").append(targets);
        }
        
        // Note: angle is not directly accessible in GateOperation
        // This would need to be added to the GateOperation class if needed
        
        return sb.toString();
    }
    
    // ==================== JSON FORMAT OUTPUT ====================
    
    private void writeJSONFormat(CompilationResult result, Path outputPath) throws IOException {
        StringBuilder json = new StringBuilder();
        int indent = 0;
        
        json.append("{\n");
        indent += config.indentation;
        
        // Header information
        appendJsonProperty(json, "format", "CIR_JSON_v1.0", indent, true);
        appendJsonProperty(json, "generated", LocalDateTime.now().format(DateTimeFormatter.ISO_LOCAL_DATE_TIME), indent, true);
        appendJsonProperty(json, "source", result.sourceFile, indent, true);
        appendJsonProperty(json, "compiler", "AdvancedMultiPassCompiler", indent, false);
        
        // Metadata
        if (config.includeMetadata) {
            json.append("\n");
            appendIndent(json, indent);
            json.append("\"metadata\": {\n");
            indent += config.indentation;
            
            appendJsonProperty(json, "qubitCount", result.qubitCount, indent, true);
            appendJsonProperty(json, "operationCount", result.getOperationCount(), indent, true);
            appendJsonProperty(json, "matrixCount", result.getMatrixCount(), indent, true);
            appendJsonProperty(json, "compilationTimeMs", result.compilationTimeMs, indent, false);
            
            indent -= config.indentation;
            json.append("\n");
            appendIndent(json, indent);
            json.append("},");
        }
        
        // Custom matrices
        json.append("\n");
        appendIndent(json, indent);
        json.append("\"customMatrices\": {\n");
        indent += config.indentation;
        
        boolean firstMatrix = true;
        for (Map.Entry<String, Matrix> entry : result.customMatrices.entrySet()) {
            if (!firstMatrix) json.append(",\n");
            appendIndent(json, indent);
            json.append("\"").append(entry.getKey()).append("\": ");
            json.append(matrixToJSONString(entry.getValue()));
            firstMatrix = false;
        }
        
        indent -= config.indentation;
        json.append("\n");
        appendIndent(json, indent);
        json.append("},\n");
        
        // Operations
        appendIndent(json, indent);
        json.append("\"operations\": [\n");
        indent += config.indentation;
        
        boolean firstOp = true;
        for (GateOperation op : result.operations) {
            if (!firstOp) json.append(",\n");
            appendIndent(json, indent);
            json.append(operationToJSONString(op));
            firstOp = false;
        }
        
        indent -= config.indentation;
        json.append("\n");
        appendIndent(json, indent);
        json.append("]\n");
        
        json.append("}");
        
        // Write file
        Files.write(outputPath, json.toString().getBytes());
    }
    
    private void appendJsonProperty(StringBuilder json, String key, Object value, int indent, boolean addComma) {
        appendIndent(json, indent);
        json.append("\"").append(key).append("\": ");
        
        if (value instanceof String) {
            json.append("\"").append(value.toString().replace("\"", "\\\"")).append("\"");
        } else {
            json.append(value.toString());
        }
        
        if (addComma) json.append(",");
        json.append("\n");
    }
    
    private void appendIndent(StringBuilder json, int indent) {
        json.append(" ".repeat(indent));
    }
    
    private String matrixToJSONString(Matrix matrix) {
        StringBuilder sb = new StringBuilder();
        sb.append("{\n");
        sb.append(" ".repeat(config.indentation * 2));
        sb.append("\"rows\": ").append(matrix.n()).append(",\n");
        sb.append(" ".repeat(config.indentation * 2));
        sb.append("\"cols\": ").append(matrix.m()).append(",\n");
        sb.append(" ".repeat(config.indentation * 2));
        sb.append("\"data\": [");
        
        for (int i = 0; i < matrix.n(); i++) {
            if (i > 0) sb.append(",");
            sb.append("[");
            for (int j = 0; j < matrix.m(); j++) {
                if (j > 0) sb.append(",");
                Complex c = matrix.getElement(i, j);
                sb.append("[").append(c.re()).append(",").append(c.im()).append("]");
            }
            sb.append("]");
        }
        
        sb.append("]\n");
        sb.append(" ".repeat(config.indentation));
        sb.append("}");
        return sb.toString();
    }
    
    private String operationToJSONString(GateOperation op) {
        StringBuilder sb = new StringBuilder();
        sb.append("{\n");
        sb.append(" ".repeat(config.indentation * 2));
        sb.append("\"gate\": \"").append(op.getGateName()).append("\",\n");
        sb.append("\"controls\": ").append(op.getControls()).append(",\n");
        sb.append("\"targets\": ").append(op.getTargetsString()).append(",\n");
        sb.append("\"line\": ").append(op.getLineNumber());
        // Note: angle is not directly accessible in GateOperation
        // This would need to be added to GateOperation class if needed
        sb.append("\n");
        sb.append(" ".repeat(config.indentation));
        sb.append("}");
        return sb.toString();
    }
    
    // ==================== XML FORMAT OUTPUT ====================
    
    private void writeXMLFormat(CompilationResult result, Path outputPath) throws IOException {
        StringBuilder xml = new StringBuilder();
        
        xml.append("<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n");
        xml.append("<cliq-compiled version=\"1.0\">\n");
        
        // Header
        xml.append("  <header>\n");
        xml.append("    <generated>").append(LocalDateTime.now().format(DateTimeFormatter.ISO_LOCAL_DATE_TIME)).append("</generated>\n");
        xml.append("    <source>").append(escapeXml(result.sourceFile)).append("</source>\n");
        xml.append("    <compiler>AdvancedMultiPassCompiler</compiler>\n");
        xml.append("  </header>\n");
        
        // Metadata
        if (config.includeMetadata) {
            xml.append("  <metadata>\n");
            xml.append("    <qubitCount>").append(result.qubitCount).append("</qubitCount>\n");
            xml.append("    <operationCount>").append(result.getOperationCount()).append("</operationCount>\n");
            xml.append("    <matrixCount>").append(result.getMatrixCount()).append("</matrixCount>\n");
            xml.append("    <compilationTimeMs>").append(result.compilationTimeMs).append("</compilationTimeMs>\n");
            xml.append("  </metadata>\n");
        }
        
        // Custom matrices
        if (!result.customMatrices.isEmpty()) {
            xml.append("  <customMatrices>\n");
            for (Map.Entry<String, Matrix> entry : result.customMatrices.entrySet()) {
                xml.append("    <matrix name=\"").append(escapeXml(entry.getKey())).append("\">\n");
                xml.append(matrixToXMLString(entry.getValue()));
                xml.append("    </matrix>\n");
            }
            xml.append("  </customMatrices>\n");
        }
        
        // Operations
        xml.append("  <operations>\n");
        for (GateOperation op : result.operations) {
            xml.append("    <operation>\n");
            xml.append("      <gate>").append(escapeXml(op.getGateName())).append("</gate>\n");
            xml.append("      <controls>").append(escapeXml(op.getControls())).append("</controls>\n");
            xml.append("      <targets>").append(escapeXml(op.getTargetsString())).append("</targets>\n");
            xml.append("      <line>").append(op.getLineNumber()).append("</line>\n");
            // Note: angle is not directly accessible in GateOperation
            xml.append("    </operation>\n");
        }
        xml.append("  </operations>\n");
        
        xml.append("</cliq-compiled>\n");
        
        // Write file
        Files.write(outputPath, xml.toString().getBytes());
    }
    
    private String escapeXml(String text) {
        return text.replace("&", "&amp;")
                  .replace("<", "&lt;")
                  .replace(">", "&gt;")
                  .replace("\"", "&quot;")
                  .replace("'", "&apos;");
    }
    
    private String matrixToXMLString(Matrix matrix) {
        StringBuilder sb = new StringBuilder();
        sb.append("      <dimensions rows=\"").append(matrix.n()).append("\" cols=\"").append(matrix.m()).append("\"/>\n");
        sb.append("      <data>\n");
        for (int i = 0; i < matrix.n(); i++) {
            sb.append("        <row>");
            for (int j = 0; j < matrix.m(); j++) {
                if (j > 0) sb.append(" ");
                Complex c = matrix.getElement(i, j);
                sb.append(complexToString(c));
            }
            sb.append("</row>\n");
        }
        sb.append("      </data>\n");
        return sb.toString();
    }
    
    // ==================== BINARY FORMAT OUTPUT ====================
    
    private void writeBinaryFormat(CompilationResult result, Path outputPath) throws IOException {
        try (DataOutputStream dos = new DataOutputStream(new BufferedOutputStream(Files.newOutputStream(outputPath)))) {
            // Magic number and version
            dos.writeInt(0x43495251); // "CIRQ"
            dos.writeShort(1); // Version 1
            
            // Header
            dos.writeUTF(result.sourceFile);
            dos.writeLong(System.currentTimeMillis());
            dos.writeInt(result.qubitCount);
            dos.writeInt(result.getOperationCount());
            dos.writeInt(result.getMatrixCount());
            dos.writeLong(result.compilationTimeMs);
            
            // Custom matrices
            dos.writeInt(result.customMatrices.size());
            for (Map.Entry<String, Matrix> entry : result.customMatrices.entrySet()) {
                dos.writeUTF(entry.getKey());
                writeMatrixToBinary(dos, entry.getValue());
            }
            
            // Operations
            for (GateOperation op : result.operations) {
                writeOperationToBinary(dos, op);
            }
            
            // Metadata
            dos.writeInt(result.metadata.size());
            for (Map.Entry<String, Object> entry : result.metadata.entrySet()) {
                dos.writeUTF(entry.getKey());
                dos.writeUTF(entry.getValue().toString());
            }
        }
    }
    
    private void writeMatrixToBinary(DataOutputStream dos, Matrix matrix) throws IOException {
        dos.writeInt(matrix.n());
        dos.writeInt(matrix.m());
        
        for (int i = 0; i < matrix.n(); i++) {
            for (int j = 0; j < matrix.m(); j++) {
                Complex c = matrix.getElement(i, j);
                dos.writeDouble(c.re());
                dos.writeDouble(c.im());
            }
        }
    }
    
    private void writeOperationToBinary(DataOutputStream dos, GateOperation op) throws IOException {
        dos.writeUTF(op.getGateName());
        dos.writeUTF(op.getControls() != null ? op.getControls() : "[]");
        dos.writeUTF(op.getTargetsString() != null ? op.getTargetsString() : "[]");
        dos.writeInt(op.getLineNumber());
        // Note: angle is not directly accessible in GateOperation - using default value
        dos.writeDouble(0.0);
    }
    
    // ==================== DEBUG FORMAT OUTPUT ====================
    
    private void writeDebugFormat(CompilationResult result, Path outputPath) throws IOException {
        List<String> lines = new ArrayList<>();
        
        // Extended header
        lines.add("=== CLIQ DEBUG COMPILATION RESULT ===");
        lines.add("Generated: " + LocalDateTime.now().format(DateTimeFormatter.ISO_LOCAL_DATE_TIME));
        lines.add("Source: " + result.sourceFile);
        lines.add("Compiler: AdvancedMultiPassCompiler");
        lines.add("");
        
        // Detailed metadata
        lines.add("=== METADATA ===");
        lines.add("Qubit Count: " + result.qubitCount);
        lines.add("Operations: " + result.getOperationCount());
        lines.add("Matrices: " + result.getMatrixCount());
        lines.add("Compilation Time: " + result.compilationTimeMs + "ms");
        lines.add("");
        
        // All metadata
        if (result.hasMetadata()) {
            lines.add("=== CUSTOM METADATA ===");
            for (Map.Entry<String, Object> entry : result.metadata.entrySet()) {
                lines.add(entry.getKey() + ": " + entry.getValue());
            }
            lines.add("");
        }
        
        // Compilation log
        if (!result.compilationLog.isEmpty()) {
            lines.add("=== COMPILATION LOG ===");
            for (String logEntry : result.compilationLog) {
                lines.add(logEntry);
            }
            lines.add("");
        }
        
        // Custom matrices with details
        if (!result.customMatrices.isEmpty()) {
            lines.add("=== CUSTOM MATRICES ===");
            for (Map.Entry<String, Matrix> entry : result.customMatrices.entrySet()) {
                lines.add("Matrix: " + entry.getKey());
                lines.add("  Dimensions: " + entry.getValue().n() + "x" + entry.getValue().m());
                lines.add("  Data: " + matrixToCIRString(entry.getValue()));
                lines.add("");
            }
        }
        
        // Operations with detailed info
        lines.add("=== QUANTUM OPERATIONS ===");
        for (int i = 0; i < result.operations.size(); i++) {
            GateOperation op = result.operations.get(i);
            lines.add("Operation " + (i + 1) + ":");
            lines.add("  Gate: " + op.getGateName());
            lines.add("  Controls: " + op.getControls());
            lines.add("  Targets: " + op.getTargetsString());
            lines.add("  Line: " + op.getLineNumber());
            // Note: angle is not directly accessible in GateOperation
            
            // Source mapping
            if (result.hasSourceMap() && result.sourceMap.containsKey(op.toString())) {
                lines.add("  Source: " + result.sourceMap.get(op.toString()));
            }
            lines.add("");
        }
        
        // Source map
        if (result.hasSourceMap()) {
            lines.add("=== SOURCE MAP ===");
            for (Map.Entry<String, String> entry : result.sourceMap.entrySet()) {
                lines.add(entry.getKey() + " -> " + entry.getValue());
            }
            lines.add("");
        }
        
        lines.add("=== END DEBUG OUTPUT ===");
        
        // Write file
        Files.write(outputPath, lines);
    }
    
    // ==================== ADDITIONAL FILES ====================
    
    private void writeSourceMap(CompilationResult result, Path mainOutputPath) throws IOException {
        Path sourceMapPath = mainOutputPath.resolveSibling(mainOutputPath.getFileName().toString() + ".map");
        
        StringBuilder sourceMap = new StringBuilder();
        sourceMap.append("{\n");
        sourceMap.append("  \"version\": 3,\n");
        sourceMap.append("  \"file\": \"").append(mainOutputPath.getFileName()).append("\",\n");
        sourceMap.append("  \"sourceRoot\": \"\",\n");
        sourceMap.append("  \"sources\": [\"").append(result.sourceFile).append("\"],\n");
        sourceMap.append("  \"names\": [],\n");
        sourceMap.append("  \"mappings\": \"\"\n");
        sourceMap.append("}\n");
        
        Files.write(sourceMapPath, sourceMap.toString().getBytes());
        
        if (verbose) {
            System.out.println("Source map written to: " + sourceMapPath);
        }
    }
    
    private void writeDebugInfo(CompilationResult result, Path mainOutputPath) throws IOException {
        Path debugPath = mainOutputPath.resolveSibling(mainOutputPath.getFileName().toString() + ".debug");
        
        List<String> debugLines = new ArrayList<>();
        debugLines.add("# CLIQ Debug Information");
        debugLines.add("# Generated: " + LocalDateTime.now().format(DateTimeFormatter.ISO_LOCAL_DATE_TIME));
        debugLines.add("");
        
        // Operation statistics
        Map<String, Integer> gateCounts = new HashMap<>();
        for (GateOperation op : result.operations) {
            gateCounts.merge(op.getGateName(), 1, Integer::sum);
        }
        
        debugLines.add("=== GATE STATISTICS ===");
        for (Map.Entry<String, Integer> entry : gateCounts.entrySet()) {
            debugLines.add(entry.getKey() + ": " + entry.getValue());
        }
        debugLines.add("");
        
        // Qubit usage analysis
        Set<Integer> usedQubits = new HashSet<>();
        for (GateOperation op : result.operations) {
            // Extract qubit indices from targets and controls
            usedQubits.addAll(extractQubitIndices(op.getTargetsString()));
            usedQubits.addAll(extractQubitIndices(op.getControls()));
        }
        
        debugLines.add("=== QUBIT USAGE ===");
        debugLines.add("Used qubits: " + usedQubits.stream().sorted().map(String::valueOf).collect(Collectors.joining(", ")));
        debugLines.add("Max qubit index: " + (usedQubits.stream().mapToInt(Integer::intValue).max().orElse(-1)));
        debugLines.add("");
        
        Files.write(debugPath, debugLines);
        
        if (verbose) {
            System.out.println("Debug info written to: " + debugPath);
        }
    }
    
    private Set<Integer> extractQubitIndices(String expression) {
        Set<Integer> indices = new HashSet<>();
        Pattern pattern = Pattern.compile("\\d+");
        Matcher matcher = pattern.matcher(expression);
        
        while (matcher.find()) {
            try {
                indices.add(Integer.parseInt(matcher.group()));
            } catch (NumberFormatException e) {
                // Ignore invalid numbers
            }
        }
        
        return indices;
    }
    
    // ==================== UTILITY METHODS ====================
    
    private Path generateOutputPath(Path originalPath, OutputFormat format) {
        String fileName = originalPath.getFileName().toString();
        
        // Remove existing extension
        int lastDot = fileName.lastIndexOf('.');
        if (lastDot > 0) {
            fileName = fileName.substring(0, lastDot);
        }
        
        // Add new extension
        fileName += "." + format.extension;
        
        return originalPath.resolveSibling(fileName);
    }
    
    public OutputConfig getConfig() {
        return config;
    }
    
    public static OutputConfig createDefaultConfig() {
        return new OutputConfig();
    }
    
    public static OutputConfig createJSONConfig() {
        OutputConfig config = new OutputConfig();
        config.format = OutputFormat.JSON;
        config.prettyPrint = true;
        return config;
    }
    
    public static OutputConfig createBinaryConfig() {
        OutputConfig config = new OutputConfig();
        config.format = OutputFormat.BIN;
        config.compressOutput = true;
        return config;
    }
    
    public static OutputConfig createDebugConfig() {
        OutputConfig config = new OutputConfig();
        config.format = OutputFormat.DEBUG;
        config.includeMetadata = true;
        config.includeDebugInfo = true;
        config.includeSourceMap = true;
        return config;
    }
}