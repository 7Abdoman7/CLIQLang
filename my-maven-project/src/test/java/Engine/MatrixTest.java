package Engine;

public class MatrixTest {
    public static void main(String[] args) {
        System.out.println("Running matrix creation and evaluation tests...");
        testMatrixCreationAndEvaluation();

        System.out.println("Running unitary check tests...");
        testMatrixUnitaryCheck();

        System.out.println("Running additional tests...");
        testAdditionalCases();
    }

    public static void testMatrixCreationAndEvaluation() {
        try {
            Matrix matrix = Matrix.parseMatrixWithExpressions("[e^(pi/4) 0, 0 e^(2*pi/5)]");
            System.out.println("Matrix created: " + matrix.toString());
        } catch (Exception e) {
            System.err.println("Matrix creation with expression failed: " + e.getMessage());
        }
    }

    public static void testMatrixUnitaryCheck() {
        try {
            // Create a unitary matrix for testing
            // Example: [1/sqrt(2) -i/sqrt(2), i/sqrt(2) 1/sqrt(2)]
            Complex[][] data = {
                {new Complex((float)(1 / Math.sqrt(2)), 0f), new Complex(0f, (float)(-1 / Math.sqrt(2)))},
                {new Complex(0f, (float)(1 / Math.sqrt(2))), new Complex((float)(1 / Math.sqrt(2)), 0f)}
            };

            Matrix unitaryMatrix = new Matrix(2);
            unitaryMatrix.setData(data);

            if (unitaryMatrix.isUnitary()) {
                System.out.println("Matrix is unitary.");
            } else {
                System.out.println("Matrix is not unitary.");
            }
        } catch (Exception e) {
            System.err.println("Unitary check failed: " + e.getMessage());
        }
    }

    public static void testAdditionalCases() {
        try {
            // Test identity matrix
            Matrix identityMatrix = Matrix.parseMatrixWithExpressions("[1 0, 0 1]");
            System.out.println("Identity Matrix isUnitary: " + identityMatrix.isUnitary());

            // Test non-unitary with random values
            Matrix nonUnitary = Matrix.parseMatrixWithExpressions("[2 3, 4 5]");
            System.out.println("Non-Unitary Matrix isUnitary: " + nonUnitary.isUnitary());

            // Test with zero matrix
            Matrix zeroMatrix = Matrix.parseMatrixWithExpressions("[0 0, 0 0]");
            System.out.println("Zero Matrix isUnitary: " + zeroMatrix.isUnitary());

            // Test another valid unitary matrix
            Complex[][] data = {
                {new Complex(1, 0), new Complex(0, 0)},
                {new Complex(0, 0), new Complex(-1, 0)}
            };

            Matrix anotherUnitary = new Matrix(2);
            anotherUnitary.setData(data);
            System.out.println("Another Matrix isUnitary: " + anotherUnitary.isUnitary());

        } catch (Exception e) {
            System.err.println("Additional tests failed: " + e.getMessage());
        }
    }
}


