package Engine;

/**
 * Stub class to resolve test dependencies.
 * This class appears to be referenced by Complex.toString() for formatting purposes.
 */
public class Easy {
    
    /**
     * Placeholder method that may be used for easy/simple formatting
     */
    public static String format(Object obj) {
        if (obj == null) {
            return "null";
        }
        return obj.toString();
    }
    
    /**
     * Format a double value with specified precision
     */
    public static String format(double value, int digits) {
        if (digits <= 0) {
            return String.valueOf(value);
        }
        return String.format("%." + digits + "g", value);
    }
    
    /**
     * Placeholder method that may be used for simple display
     */
    public static void display(Object obj) {
        System.out.println(format(obj));
    }
}
