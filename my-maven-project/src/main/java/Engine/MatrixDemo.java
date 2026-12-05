package Engine;

/**
 * Standalone demo program to showcase matrix evaluation and unitary checking functionality
 */
public class MatrixDemo {
    public static void main(String[] args) {
        System.out.println("=== CLIQ Matrix Expression Evaluation and Unitary Check Demo ===\n");
        
        testExpressionEvaluation();
        testUnitaryMatrices();
        testComplexExpressions();
        
        System.out.println("\n=== Demo completed successfully! ===");
    }
    
    public static void testExpressionEvaluation() {
        System.out.println("1. Testing Matrix Expression Evaluation:");
        System.out.println("----------------------------------------");
        
        try {
            // Test basic expressions
            Matrix matrix1 = Matrix.parseMatrixWithExpressions("[1 0, 0 1]");
            System.out.println("Identity matrix [1 0, 0 1]:");
            System.out.println(matrix1.toString());
            
            // Test with pi and e expressions
            Matrix matrix2 = Matrix.parseMatrixWithExpressions("[e^(pi/4) 0, 0 cos(pi/2)]");
            System.out.println("Matrix with expressions [e^(pi/4) 0, 0 cos(pi/2)]:");
            System.out.println(matrix2.toString());
            
            // Test with more complex expressions
            Matrix matrix3 = Matrix.parseMatrixWithExpressions("[sqrt(2)/2 sqrt(2)/2, sqrt(2)/2 -sqrt(2)/2]");
            System.out.println("Matrix with square root expressions:");
            System.out.println(matrix3.toString());
            
        } catch (Exception e) {
            System.err.println("Error in expression evaluation: " + e.getMessage());
        }
    }
    
    public static void testUnitaryMatrices() {
        System.out.println("2. Testing Unitary Matrix Detection:");
        System.out.println("-----------------------------------");
        
        try {
            // Test identity matrix (should be unitary)
            Matrix identity = Matrix.parseMatrixWithExpressions("[1 0, 0 1]");
            System.out.println("Identity matrix is unitary: " + identity.isUnitary());
            
            // Test Pauli-X matrix (should be unitary)
            Matrix pauliX = Matrix.parseMatrixWithExpressions("[0 1, 1 0]");
            System.out.println("Pauli-X matrix [0 1, 1 0] is unitary: " + pauliX.isUnitary());
            
            // Test Pauli-Z matrix (should be unitary)
            Matrix pauliZ = Matrix.parseMatrixWithExpressions("[1 0, 0 -1]");
            System.out.println("Pauli-Z matrix [1 0, 0 -1] is unitary: " + pauliZ.isUnitary());
            
            // Test Hadamard matrix (should be unitary)
            Matrix hadamard = Matrix.parseMatrixWithExpressions("[sqrt(2)/2 sqrt(2)/2, sqrt(2)/2 -sqrt(2)/2]");
            System.out.println("Hadamard matrix is unitary: " + hadamard.isUnitary());
            
            // Test random matrix (should NOT be unitary)
            Matrix random = Matrix.parseMatrixWithExpressions("[2 3, 4 5]");
            System.out.println("Random matrix [2 3, 4 5] is unitary: " + random.isUnitary());
            
        } catch (Exception e) {
            System.err.println("Error in unitary testing: " + e.getMessage());
        }
    }
    
    public static void testComplexExpressions() {
        System.out.println("\\n3. Testing Complex Mathematical Expressions:");
        System.out.println("--------------------------------------------");
        
        try {
            // Test with trigonometric functions
            Matrix trigMatrix = Matrix.parseMatrixWithExpressions("[cos(0) sin(0), -sin(0) cos(0)]");
            System.out.println("Rotation matrix with cos(0) and sin(0):");
            System.out.println(trigMatrix.toString());
            System.out.println("Is unitary: " + trigMatrix.isUnitary());
            
            // Test with exponential and pi
            Matrix expMatrix = Matrix.parseMatrixWithExpressions("[e^0 0, 0 e^(pi*0)]");
            System.out.println("\\nExponential matrix [e^0 0, 0 e^(pi*0)]:");
            System.out.println(expMatrix.toString());
            System.out.println("Is unitary: " + expMatrix.isUnitary());
            
            // Test complex matrix with mixed expressions
            Matrix complexMatrix = Matrix.parseMatrixWithExpressions("[1/sqrt(2) 1/sqrt(2), 1/sqrt(2) -1/sqrt(2)]");
            System.out.println("\\nNormalized Hadamard matrix:");
            System.out.println(complexMatrix.toString());
            System.out.println("Is unitary: " + complexMatrix.isUnitary());
            
        } catch (Exception e) {
            System.err.println("Error in complex expression testing: " + e.getMessage());
        }
    }
}
