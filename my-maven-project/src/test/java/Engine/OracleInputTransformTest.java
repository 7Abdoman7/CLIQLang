package Engine;

import org.junit.jupiter.api.Test;
import static org.junit.jupiter.api.Assertions.*;

import java.util.Vector;

public class OracleInputTransformTest {

    @Test
    public void testTransformSingleVariable() {
        Vector<Integer> minterms = new Vector<>();
        minterms.add(1);
        Vector<Integer> result = OracleInputTransform.transform(1, minterms);
        assertEquals(1, result.size());
        assertEquals(1, result.get(0));
    }

    @Test
    public void testTransformXORFunction() {
        // XOR function: f(x1,x0) = x1 XOR x0
        // Truth table: [0,1,1,0] -> minterms [1,2]
        // Reed-Muller form: x0 + x1 -> coefficients [0,1,1,0] -> minterms [1,2]
        Vector<Integer> minterms = new Vector<>();
        minterms.add(1); // 01
        minterms.add(2); // 10
        Vector<Integer> result = OracleInputTransform.transform(2, minterms);
        assertEquals(2, result.size());
        assertTrue(result.contains(1));
        assertTrue(result.contains(2));
    }
    
    @Test
    public void testTransformANDFunction() {
        // AND function: f(x1,x0) = x1 AND x0
        // Truth table: [0,0,0,1] -> minterms [3]
        // Reed-Muller form: x0*x1 -> coefficients [0,0,0,1] -> minterms [3]
        Vector<Integer> minterms = new Vector<>();
        minterms.add(3); // 11
        Vector<Integer> result = OracleInputTransform.transform(2, minterms);
        assertEquals(1, result.size());
        assertTrue(result.contains(3));
    }

    @Test
    public void testTransformEdgeCases() {
        Vector<Integer> minterms = new Vector<>();
        Vector<Integer> result = OracleInputTransform.transform(0, minterms);
        assertEquals(0, result.size());

        minterms.add(3);
        result = OracleInputTransform.transform(2, minterms);
        assertEquals(1, result.size());
        assertEquals(3, result.get(0));
    }

    @Test
    public void testOutOfBoundsMinterm() {
        Vector<Integer> minterms = new Vector<>();
        minterms.add(-1);
        minterms.add(4);
        Vector<Integer> result = OracleInputTransform.transform(2, minterms);
        assertEquals(0, result.size());
    }
    
    @Test
    public void testTransformConstantFunction() {
        // Constant 1 function: f(x1,x0) = 1
        // Truth table: [1,1,1,1] -> minterms [0,1,2,3]
        // Reed-Muller form: 1 -> coefficients [1,0,0,0] -> minterms [0]
        Vector<Integer> minterms = new Vector<>();
        minterms.add(0);
        minterms.add(1);
        minterms.add(2);
        minterms.add(3);
        Vector<Integer> result = OracleInputTransform.transform(2, minterms);
        assertEquals(1, result.size());
        assertTrue(result.contains(0));
    }
    
    @Test
    public void testTransformThreeVariables() {
        // Test with 3 variables: f(x2,x1,x0) = x0
        // Truth table: [0,1,0,1,0,1,0,1] -> minterms [1,3,5,7]
        // Reed-Muller form: x0 -> coefficients [0,1,0,0,0,0,0,0] -> minterms [1]
        Vector<Integer> minterms = new Vector<>();
        minterms.add(1);
        minterms.add(3);
        minterms.add(5);
        minterms.add(7);
        Vector<Integer> result = OracleInputTransform.transform(3, minterms);
        assertEquals(1, result.size());
        assertTrue(result.contains(1));
    }
    
    @Test
    public void testTransformComplexFunction() {
        // Test with a more complex function: f(x1,x0) = x1 XOR (NOT x0)
        // Truth table: [1,0,0,1] -> minterms [0,3]
        // This should transform to Reed-Muller form
        Vector<Integer> minterms = new Vector<>();
        minterms.add(0);
        minterms.add(3);
        Vector<Integer> result = OracleInputTransform.transform(2, minterms);
        // The result should be the Reed-Muller coefficients for this function
        assertNotNull(result);
        assertTrue(result.size() > 0);
    }
}

