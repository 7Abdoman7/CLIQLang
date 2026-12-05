package CLIQ.CLI;

import java.util.Scanner;

/**
 * Configuration class for the quantum computer simulator.
 * Focused on configuring noise parameters only.
 */
public class SimulatorConfig {
    private double noiseDepolarization;
    private double gateFidelity;
    private double dampingProbability;

    public SimulatorConfig() {
        // Default values
        this.noiseDepolarization = 0.0;
        this.gateFidelity = 1.0;
        this.dampingProbability = 0.0;
    }

    /**
     * Interactive configuration setup
     */
    public void configure(Scanner scanner) {
        System.out.println("\n=== Configuring Noise ===");
        System.out.println("Please configure your simulation noise settings:\n");

        configureNoise(scanner);
        configureDamping(scanner);
        configureFidelity(scanner);

        System.out.println("\n=== Configuration Summary ===");
        printConfiguration();
        System.out.println("Configuration complete!\n");
    }

    private void configureNoise(Scanner scanner) {
        System.out.println("\n2. Noise Depolarization:");
        System.out.println("   Range: 0.0 to 1.0 (0 = no noise, 1 = maximum noise)");
        System.out.print("   Enter noise level (0.0-1.0): ");

        while (true) {
            String input = scanner.nextLine().trim();
            try {
                double noise = Double.parseDouble(input);
                if (noise >= 0.0 && noise <= 1.0) {
                    this.noiseDepolarization = noise;
                    System.out.println("   ✓ Noise depolarization: " + noise);
                    break;
                } else {
                    System.out.print("   Invalid range. Please enter a value between 0.0 and 1.0: ");
                }
            } catch (NumberFormatException e) {
                System.out.print("   Invalid input. Please enter a number between 0.0 and 1.0: ");
            }
        }
    }

    // Amplitude damping configuration: single probability per target per gate
    private void configureDamping(Scanner scanner) {
        System.out.println("\n3. Amplitude Damping:");
        System.out.println("   - Damping Probability: Probability that |1> decays to |0> after each gate (0.0-1.0)");
        System.out.print("   Enter damping probability (0.0-1.0): ");
        while (true) {
            String input = scanner.nextLine().trim();
            try {
                double prob = Double.parseDouble(input);
                if (prob >= 0.0 && prob <= 1.0) {
                    this.dampingProbability = prob;
                    System.out.println("   ✓ Damping probability: " + prob);
                    break;
                } else {
                    System.out.print("   Invalid range. Please enter a value between 0.0 and 1.0: ");
                }
            } catch (NumberFormatException e) {
                System.out.print("   Invalid input. Please enter a number between 0.0 and 1.0: ");
            }
        }
    }

    private void configureFidelity(Scanner scanner) {
        System.out.println("\n4. Gate Fidelity:");
        System.out.println("   Range: 0.0 to 1.0 (0 = no fidelity, 1 = perfect fidelity)");
        System.out.print("   Enter gate fidelity (0.0-1.0): ");

        while (true) {
            String input = scanner.nextLine().trim();
            try {
                double fidelity = Double.parseDouble(input);
                if (fidelity >= 0.0 && fidelity <= 1.0) {
                    this.gateFidelity = fidelity;
                    System.out.println("   ✓ Gate fidelity: " + fidelity);
                    break;
                } else {
                    System.out.print("   Invalid range. Please enter a value between 0.0 and 1.0: ");
                }
            } catch (NumberFormatException e) {
                System.out.print("   Invalid input. Please enter a number between 0.0 and 1.0: ");
            }
        }
    }

    private void printConfiguration() {
        System.out.println("   Noise Depolarization: " + noiseDepolarization);
        System.out.println("   Damping Probability: " + dampingProbability);
        System.out.println("   Gate Fidelity: " + gateFidelity);
    }

    // Getters
    public double getNoiseDepolarization() {
        return noiseDepolarization;
    }

    public double getGateFidelity() {
        return gateFidelity;
    }

    public double getDampingProbability() {
        return dampingProbability;
    }

    /**
     * Apply the configuration to the simulator
     * This method can be extended to actually configure the simulator
     */
    public void applyConfiguration() {
        System.out.println("Applying configuration...");
        if (noiseDepolarization > 0.0) {
            System.out.println("   - Depolarizing noise enabled with probability p = " + noiseDepolarization + " per target after each gate");
        }
        if (dampingProbability > 0.0) {
            System.out.println("   - Amplitude damping enabled with probability p = " + dampingProbability + " per target after each gate");
        }
        if (gateFidelity < 1.0) {
            System.out.println("   - Gate fidelity enabled: composing a small unitary error with strength based on fidelity = " + gateFidelity);
        }
        System.out.println("Configuration applied successfully!");
    }
} 