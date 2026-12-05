package CLIQ.VQE.Core;

import org.junit.jupiter.api.Test;
import static org.junit.jupiter.api.Assertions.*;

public class ReproduceVQEParams {

    @Test
    public void testLoopParameterCounting() {
        String circuit = 
            "for [2]:\n" +
            "    Rx(@) [0]\n" +
            "endfor";
            
        ParameterManager pm = new ParameterManager(circuit);
        double[] params = pm.getInitialParameters();
        
        // Expected: 2 parameters (one for each iteration)
        // Current implementation: 1 parameter (counts '@' in the string)
        assertEquals(2, params.length, "Should have 2 parameters for loop of size 2");
    }

    @Test
    public void testMacroParameterCounting() {
        String circuit = 
            "MACRO MyGate [q]:\n" +
            "    Rx(@) [] [q]\n" +
            "end\n" +
            "\n" +
            "MyGate [0]\n" +
            "MyGate [1]";
            
        ParameterManager pm = new ParameterManager(circuit);
        double[] params = pm.getInitialParameters();
        
        // Expected: 2 parameters (one for each macro usage)
        // Current implementation: 1 parameter (counts '@' in the macro definition)
        assertEquals(2, params.length, "Should have 2 parameters for 2 macro usages");
    }
    
    @Test
    public void testNestedLoopParameterCounting() {
        String circuit = 
            "for [2]:\n" +
            "    for [3]:\n" +
            "        Rx(@) [0]\n" +
            "    endfor\n" +
            "endfor";
            
        ParameterManager pm = new ParameterManager(circuit);
        double[] params = pm.getInitialParameters();
        
        // Expected: 2 * 3 = 6 parameters
        // Current implementation: 1 parameter
        assertEquals(6, params.length, "Should have 6 parameters for nested loops");
    }
}
