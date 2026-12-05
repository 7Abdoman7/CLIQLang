package CLIQ.VQE.Core;

import org.junit.jupiter.api.Test;
import static org.junit.jupiter.api.Assertions.*;
import CLIQ.VQE.Core.ParameterManager;
import CLIQ.VQE.Core.ParameterManager.ParameterizationResult;
import java.util.Arrays;

public class ParameterCountingTest {

        @Test
        public void testMultiTargetParameterCounting() {
            String circuit = "RX(@) [] [0, 1, 2]";
            ParameterManager pm = new ParameterManager(circuit);
            double[] params = pm.getInitialParameters();
            
            System.out.println("Params length for 'RX(@) [] [0, 1, 2]': " + params.length);
            // Expect 3 parameters: one for each qubit
            assertEquals(3, params.length, "Should have 3 parameters for RX(@) applied to 3 qubits");
        }
    
            @Test
    
            public void testLoopParameterCounting() {
    
                String circuit = 
    
                    "for i [range(2)]:\n" +
    
                    "    RX(@) [] [i]\n" +
    
                    "end";
    
                ParameterManager pm = new ParameterManager(circuit);
    
                double[] params = pm.getInitialParameters();
    
                
    
                System.out.println("Params length for loop range(2): " + params.length);
    
                // Expect 2 parameters
    
                assertEquals(2, params.length, "Should have 2 parameters for loop with 2 iterations");
    
            }
    
            
    
    @Test
    public void testMixedParameterCounting() {
        // RX(@) on 0,1 (2 params)
        // RY(@) on 2 (1 param)
        // Loop 2 times RZ(@) on 0 (2 params)
        // Total: 5 params
        String circuit = 
            "RX(@) [] [0, 1]\n" +
            "RY(@) [] [2]\n" +
            "for i [range(2)]:\n" +
            "    RZ(@) [] [0]\n" +
            "end";
            
        ParameterManager pm = new ParameterManager(circuit);
        double[] params = pm.getInitialParameters();
        
        System.out.println("Params length for mixed circuit: " + params.length);
        assertEquals(5, params.length, "Should have 5 parameters total");
    }

    @Test
    public void testParameterSubstitution() {
        String circuit = "RX(@) [] [0, 1]";
        ParameterManager pm = new ParameterManager(circuit);
        
        double[] params = new double[]{0.1, 0.2};
        String substitutedCircuit = pm.substituteParameters(params);
        
        System.out.println("Substituted circuit:\n" + substitutedCircuit);
        
        assertTrue(substitutedCircuit.contains("RX(0.100000) [] [0]"), "Should contain first substituted gate");
        assertTrue(substitutedCircuit.contains("RX(0.200000) [] [1]"), "Should contain second substituted gate");
    }
}
