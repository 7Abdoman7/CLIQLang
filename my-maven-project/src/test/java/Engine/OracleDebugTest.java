package Engine;

import java.util.Vector;

public class OracleDebugTest {
    public static void main(String[] args) {
        System.out.println("Testing Reed-Muller transformation");
        
        // Test 1: Single variable, minterm 1 (function f(x) = x)
        System.out.println("\n=== Test 1: 1 variable, minterm 1 ===");
        Vector<Integer> minterms1 = new Vector<>();
        minterms1.add(1);
        Vector<Integer> result1 = OracleInputTransform.transform(1, minterms1);
        System.out.println("Input minterms: " + minterms1);
        System.out.println("Reed-Muller result: " + result1);
        
        // Test 2: Two variables, minterms 1,3 (function f(x,y) = x XOR y)
        System.out.println("\n=== Test 2: 2 variables, minterms 1,3 ===");
        Vector<Integer> minterms2 = new Vector<>();
        minterms2.add(1);
        minterms2.add(3);
        Vector<Integer> result2 = OracleInputTransform.transform(2, minterms2);
        System.out.println("Input minterms: " + minterms2);
        System.out.println("Reed-Muller result: " + result2);
        
        // Test 3: Two variables, minterm 3 only
        System.out.println("\n=== Test 3: 2 variables, minterm 3 ===");
        Vector<Integer> minterms3 = new Vector<>();
        minterms3.add(3);
        Vector<Integer> result3 = OracleInputTransform.transform(2, minterms3);
        System.out.println("Input minterms: " + minterms3);
        System.out.println("Reed-Muller result: " + result3);
        
        // Test 4: Show the transformation matrix for 2 variables
        System.out.println("\n=== Reed-Muller Matrix for 2 variables ===");
        showTransformationMatrix(2);
    }
    
    private static void showTransformationMatrix(int numVars) {
        int size = 1 << numVars;
        System.out.println("Truth table positions: 00(0), 01(1), 10(2), 11(3)");
        System.out.println("Reed-Muller terms: 1, x, y, xy");
        
        // Manually show what the transformation should do for 2 variables
        System.out.println("Standard truth table -> Reed-Muller coefficients");
        System.out.println("For f(x,y) with minterms [1,3] (XOR function):");
        System.out.println("Truth table: [0,1,0,1] -> should become [0,1,1,0]");
        System.out.println("Meaning: f = x + y (no constant, no xy term)");
    }
}
