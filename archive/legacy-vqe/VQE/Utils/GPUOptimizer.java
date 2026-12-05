package CLIQ.VQE.Utils;

import java.lang.management.ManagementFactory;
import java.lang.management.OperatingSystemMXBean;

/**
 * GPU detection and optimization utilities for VQE.
 * Provides hardware-aware optimization recommendations.
 */
public class GPUOptimizer {
    
    private static final OperatingSystemMXBean osBean = ManagementFactory.getOperatingSystemMXBean();
    
    /**
     * Detects if GPU acceleration is available and beneficial.
     */
    public static GPUInfo detectGPUCapabilities() {
        GPUInfo info = new GPUInfo();
        
        // Check for CUDA availability (simplified detection)
        boolean cudaAvailable = checkCUDAAvailability();
        info.setCudaAvailable(cudaAvailable);
        
        // Check system memory
        com.sun.management.OperatingSystemMXBean sunOsBean = 
            (com.sun.management.OperatingSystemMXBean) osBean;
        long totalMemory = sunOsBean.getTotalPhysicalMemorySize();
        info.setTotalMemoryGB(totalMemory / (1024.0 * 1024.0 * 1024.0));
        
        // Check CPU cores
        int cpuCores = Runtime.getRuntime().availableProcessors();
        info.setCpuCores(cpuCores);
        
        // Determine if GPU is recommended
        boolean gpuRecommended = recommendGPU(info);
        info.setGpuRecommended(gpuRecommended);
        
        // Estimate speedup
        double estimatedSpeedup = estimateGPUSpeedup(info);
        info.setEstimatedSpeedup(estimatedSpeedup);
        
        return info;
    }
    
    /**
     * Checks if CUDA is available on the system.
     */
    private static boolean checkCUDAAvailability() {
        try {
            // Try to load CUDA libraries (simplified check)
            System.loadLibrary("cuda");
            return true;
        } catch (UnsatisfiedLinkError e) {
            // CUDA not available
            return false;
        } catch (Exception e) {
            // Other error, assume not available
            return false;
        }
    }
    
    /**
     * Determines if GPU acceleration is recommended.
     */
    private static boolean recommendGPU(GPUInfo info) {
        // Recommend GPU if:
        // 1. CUDA is available
        // 2. Sufficient system memory (>8GB)
        // 3. Problem size is large enough (>4 qubits typically benefits)
        if (!info.isCudaAvailable()) {
            return false;
        }
        
        if (info.getTotalMemoryGB() < 8.0) {
            return false; // Not enough memory for GPU overhead
        }
        
        return true;
    }
    
    /**
     * Estimates potential GPU speedup.
     */
    private static double estimateGPUSpeedup(GPUInfo info) {
        if (!info.isGpuRecommended()) {
            return 1.0; // No speedup
        }
        
        // Base speedup estimation
        double baseSpeedup = 2.5;
        
        // Adjust based on system specs
        if (info.getTotalMemoryGB() > 16.0) {
            baseSpeedup += 0.5; // More memory = better GPU performance
        }
        
        if (info.getCpuCores() < 8) {
            baseSpeedup += 0.3; // Weaker CPU = more benefit from GPU
        }
        
        return Math.min(baseSpeedup, 4.0); // Cap at 4x speedup
    }
    
    /**
     * Optimizes VQE parameters based on hardware capabilities.
     */
    public static VQEConfiguration optimizeForHardware(VQEConfiguration config) {
        GPUInfo gpuInfo = detectGPUCapabilities();
        
        // Adjust shot count based on hardware
        if (gpuInfo.isGpuRecommended()) {
            // GPU can handle more shots efficiently
            config.setNumShots(Math.min(config.getNumShots() * 2, 10000));
        } else {
            // CPU optimization - reduce shots for faster execution
            config.setNumShots(Math.max(config.getNumShots() / 2, 1000));
        }
        
        // Adjust optimization parameters
        if (gpuInfo.getTotalMemoryGB() > 16.0) {
            // More memory allows for larger trust regions
            config.setTrustRadius(config.getTrustRadius() * 1.2);
        }
        
        // Enable/disable GPU based on recommendation
        if (!config.isGpuForced() && !gpuInfo.isGpuRecommended()) {
            config.setGpuEnabled(false);
        }
        
        return config;
    }
    
    /**
     * Prints hardware optimization recommendations.
     */
    public static void printOptimizationRecommendations() {
        GPUInfo info = detectGPUCapabilities();
        
        System.out.println("=== Hardware Optimization Analysis ===");
        System.out.println("CPU Cores: " + info.getCpuCores());
        System.out.println("Total Memory: " + String.format("%.1f GB", info.getTotalMemoryGB()));
        System.out.println("CUDA Available: " + (info.isCudaAvailable() ? "Yes" : "No"));
        System.out.println("GPU Recommended: " + (info.isGpuRecommended() ? "Yes" : "No"));
        
        if (info.isGpuRecommended()) {
            System.out.println("Estimated GPU Speedup: " + String.format("%.1fx", info.getEstimatedSpeedup()));
            System.out.println("Recommendation: Enable GPU acceleration for better performance");
        } else {
            System.out.println("Recommendation: Use CPU optimization");
            if (!info.isCudaAvailable()) {
                System.out.println("  - Install CUDA toolkit for GPU support");
            }
            if (info.getTotalMemoryGB() < 8.0) {
                System.out.println("  - Consider upgrading RAM for better performance");
            }
        }
        System.out.println("=====================================");
    }
    
    /**
     * GPU capability information.
     */
    public static class GPUInfo {
        private boolean cudaAvailable = false;
        private boolean gpuRecommended = false;
        private double totalMemoryGB = 0.0;
        private int cpuCores = 0;
        private double estimatedSpeedup = 1.0;
        
        // Getters and setters
        public boolean isCudaAvailable() { return cudaAvailable; }
        public void setCudaAvailable(boolean cudaAvailable) { this.cudaAvailable = cudaAvailable; }
        
        public boolean isGpuRecommended() { return gpuRecommended; }
        public void setGpuRecommended(boolean gpuRecommended) { this.gpuRecommended = gpuRecommended; }
        
        public double getTotalMemoryGB() { return totalMemoryGB; }
        public void setTotalMemoryGB(double totalMemoryGB) { this.totalMemoryGB = totalMemoryGB; }
        
        public int getCpuCores() { return cpuCores; }
        public void setCpuCores(int cpuCores) { this.cpuCores = cpuCores; }
        
        public double getEstimatedSpeedup() { return estimatedSpeedup; }
        public void setEstimatedSpeedup(double estimatedSpeedup) { this.estimatedSpeedup = estimatedSpeedup; }
    }
    
    /**
     * VQE configuration optimized for hardware.
     */
    public static class VQEConfiguration {
        private boolean gpuEnabled = false;
        private boolean gpuForced = false;
        private int numShots = 8192;
        private double trustRadius = 0.1;
        
        // Getters and setters
        public boolean isGpuEnabled() { return gpuEnabled; }
        public void setGpuEnabled(boolean gpuEnabled) { this.gpuEnabled = gpuEnabled; }
        
        public boolean isGpuForced() { return gpuForced; }
        public void setGpuForced(boolean gpuForced) { this.gpuForced = gpuForced; }
        
        public int getNumShots() { return numShots; }
        public void setNumShots(int numShots) { this.numShots = numShots; }
        
        public double getTrustRadius() { return trustRadius; }
        public void setTrustRadius(double trustRadius) { this.trustRadius = trustRadius; }
    }
}