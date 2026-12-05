//  CLIQ - Quantum Computer Simulator
//  Unified Parsing Utilities

package Engine;

/**
 * Unified collection of parsing utility classes.
 * This class combines delimiter, separator, and other parsing-related classes.
 */
public class ParsingUtils {

    /**
     * Generic delimiter class for parsing operations
     */
    public static class Delimiter extends MathObject {
        private final char data;

        public Delimiter(char c) {
            this.data = c;
        }

        @Override
        public String toString() {
            return Character.toString(data);
        }
    }

    /**
     * Open delimiter class for parsing expressions
     */
    public static class OpenDelimiter extends Delimiter {
        public OpenDelimiter(char c) {
            super(c);
        }
    }

    /**
     * Close delimiter class for parsing expressions
     */
    public static class CloseDelimiter extends Delimiter {
        public CloseDelimiter(char c) {
            super(c);
        }
    }

    /**
     * Separator class for parsing comma-separated values
     */
    public static class Separator extends MathObject {
        public Separator() {}

        @Override
        public String toString() {
            return ",";
        }
    }
}
