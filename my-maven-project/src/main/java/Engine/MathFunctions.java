//  CLIQ - Quantum Computer Simulator
//  Unified Mathematical Functions

package Engine;

/**
 * Unified collection of mathematical function maps.
 * This class combines all individual math function map classes.
 */
public class MathFunctions {

    /**
     * Sine function map - operates on the real part of complex numbers
     */
    public static class SinMap extends MathMap {
        private final String name = "sin";

        public SinMap() {}

        @Override
        public MathObject apply(MathObject o) {
            if (o instanceof Complex) {
                return new Complex((float)Math.sin(((Complex) o).re()));
            }
            LOG.LOG(0, toString() + "() not defined for argument");
            return null;
        }

        @Override
        public String toString() { return name; }
    }

    /**
     * Cosine function map - operates on the real part of complex numbers
     */
    public static class CosMap extends MathMap {
        private final String name = "cos";

        public CosMap() {}

        @Override
        public MathObject apply(MathObject o) {
            if (o instanceof Complex) {
                return new Complex((float)Math.cos(((Complex) o).re()));
            }
            LOG.LOG(0, toString() + "() not defined for argument");
            return null;
        }

        @Override
        public String toString() { return name; }
    }

    /**
     * Square root function map for complex numbers
     */
    public static class SqrtMap extends MathMap {
        private final String name = "sqrt";

        public SqrtMap() {}

        @Override
        public MathObject apply(MathObject o) {
            if (o instanceof Complex) {
                float re = ((Complex) o).re();
                float im = ((Complex) o).im();

                if (im == 0) {
                    if (re >= 0) {
                        return new Complex((float)Math.sqrt(re));
                    } else {
                        return new Complex(0, (float)Math.sqrt(-re));
                    }
                }
                // For complex numbers with non-zero imaginary part, use proper complex sqrt
                float magnitude = (float)Math.sqrt(re * re + im * im);
                float angle = (float)Math.atan2(im, re);
                float sqrtMag = (float)Math.sqrt(magnitude);
                float halfAngle = angle / 2.0f;
                
                return new Complex(sqrtMag * (float)Math.cos(halfAngle), sqrtMag * (float)Math.sin(halfAngle));
            }
            LOG.LOG(0, toString() + "() not defined for argument");
            return null;
        }

        @Override
        public String toString() { return name; }
    }

    /**
     * Identity matrix generator function
     */
    public static class OneMap extends MathMap {
        private final String name = "one";

        public OneMap() {}

        @Override
        public MathObject apply(MathObject o) {
            if (o instanceof Complex) {
                int dimension = (int) ((Complex) o).re();
                return new Matrix(dimension);
            }
            LOG.LOG(0, toString() + "() not defined for argument");
            return null;
        }

        @Override
        public String toString() { return name; }
    }
}
