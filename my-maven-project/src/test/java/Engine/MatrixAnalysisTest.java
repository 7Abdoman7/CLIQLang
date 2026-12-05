package Engine;

import java.util.Vector;

public class MatrixAnalysisTest {
    public static void main(String[] args) {
        System.out.println("=== Reed-Muller Matrix Analysis ===");
        
        // Let's manually compute what the Reed-Muller matrix should be for 2 variables
        System.out.println("\nFor 2 variables (x1, x0), the Reed-Muller transformation matrix T(2) should be:");
        System.out.println("Row/Col: 00(0)  01(1)  10(2)  11(3)");
        System.out.println("Term:    1      x0     x1     x0*x1");
        System.out.println("T(2) = ");
        System.out.println("   0:   [1      0      0      0    ]  -> constant term");
        System.out.println("   1:   [1      1      0      0    ]  -> x0 term");
        System.out.println("   2:   [1      0      1      0    ]  -> x1 term");
        System.out.println("   3:   [1      1      1      1    ]  -> x0*x1 term");
        
        // Test the actual matrix computation
        System.out.println("\n=== Testing actual matrix computation ===");
        testMatrixComputation();
        
        // Test specific transformations
        System.out.println("\n=== Testing specific transformations ===");
        
        // Test XOR function: f(x1,x0) = x1 XOR x0 
        // Truth table: f(0,0)=0, f(0,1)=1, f(1,0)=1, f(1,1)=0
        // Minterms: 1, 2 (not 1,3 as I thought earlier!)
        Vector<Integer> xorMinterms = new Vector<>();
        xorMinterms.add(1); // 01
        xorMinterms.add(2); // 10
        Vector<Integer> xorResult = OracleInputTransform.transform(2, xorMinterms);
        System.out.println("XOR function minterms [1,2]: " + xorResult);
        
        // Test AND function: f(x1,x0) = x1 AND x0
        // Truth table: f(0,0)=0, f(0,1)=0, f(1,0)=0, f(1,1)=1
        // Minterms: 3
        Vector<Integer> andMinterms = new Vector<>();
        andMinterms.add(3); // 11
        Vector<Integer> andResult = OracleInputTransform.transform(2, andMinterms);
        System.out.println("AND function minterms [3]: " + andResult);
        
        // Manual verification of XOR transformation
        System.out.println("\n=== Manual XOR verification ===");
        manualXORVerification();
    }
    
    private static void testMatrixComputation() {
        // Access the private method through reflection or create a test version
        // For now, let's create our own matrix computation to verify
        byte[][] matrix = computeReedMullerMatrixTest(2);
        System.out.println("Computed Reed-Muller matrix T(2):");
        for (int i = 0; i < matrix.length; i++) {
            System.out.print("Row " + i + ": [");
            for (int j = 0; j < matrix[i].length; j++) {
                System.out.print(matrix[i][j] + (j < matrix[i].length - 1 ? ", " : ""));
            }
            System.out.println("]");
        }
    }
    
    private static byte[][] computeReedMullerMatrixTest(int n) {
        if (n <= 0) {
            if (n == 0) return new byte[][]{{1}};
            throw new IllegalArgumentException("Number of variables n must be >= 1");
        }
        if (n == 1) {
            return new byte[][]{{1, 0}, {1, 1}};
        }

        byte[][] subMatrix = computeReedMullerMatrixTest(n - 1);
        int subSize = 1 << (n - 1);
        int matrixSize = 1 << n;

        byte[][] matrix = new byte[matrixSize][matrixSize];

        for (int i = 0; i < subSize; i++) {
            for (int j = 0; j < subSize; j++) {
                // Top-left quadrant: T(n-1)
                matrix[i][j] = subMatrix[i][j];
                // Bottom-left quadrant: T(n-1)
                matrix[i + subSize][j] = subMatrix[i][j];
                // Bottom-right quadrant: T(n-1)
                matrix[i + subSize][j + subSize] = subMatrix[i][j];
            }
        }
        
        return matrix;
    }
    
    private static void manualXORVerification() {
        // XOR function: minterms [1,2] means truth table [0,1,1,0]
        System.out.println("XOR function truth table: [0,1,1,0]");
        System.out.println("Expected Reed-Muller form: 0*1 + 1*x0 + 1*x1 + 0*x0*x1 = x0 + x1");
        System.out.println("So Reed-Muller coefficients should be [0,1,1,0]");
        System.out.println("This means minterms should be [1,2] in Reed-Muller space");
        
        // Let's manually compute T * a where a = [0,1,1,0]
        byte[][] T = {{1,0,0,0}, {1,1,0,0}, {1,0,1,0}, {1,1,1,1}};
        byte[] a = {0,1,1,0};
        byte[] result = new byte[4];
        
        for (int i = 0; i < 4; i++) {
            byte sum = 0;
            for (int j = 0; j < 4; j++) {
                sum ^= (byte)(T[i][j] & a[j]);
            }
            result[i] = sum;
        }
        
        System.out.print("Manual computation result: [");
        for (int i = 0; i < result.length; i++) {
            System.out.print(result[i] + (i < result.length - 1 ? "," : ""));
        }
        System.out.println("]");
    }
}
