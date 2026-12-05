//  CLIQ - Quantum Computer Simulator
//  Unified Quantum Gate Maps

package Engine;

/**
 * Unified collection of quantum gate maps for rotation and phase operations.
 * This class combines all the individual gate map classes into a single comprehensive file.
 */
public class QuantumGates {

    /**
     * X-rotation gate map: Rx(θ) = [cos(θ/2) -i*sin(θ/2), -i*sin(θ/2) cos(θ/2)]
     */
    public static class RxMap extends MathMap {
        private final String name = "Rx";

        public RxMap() {}

        @Override
        public MathObject apply(MathObject o) {
            if (o instanceof Complex) {
                double theta = ((Complex) o).re();
                Matrix rx = new Matrix(2, 2);
                float cosThetaOver2 = (float)Math.cos(theta / 2.0);
                float sinThetaOver2 = (float)Math.sin(theta / 2.0);

                rx.setElement(0, 0, new Complex(cosThetaOver2));
                rx.setElement(0, 1, new Complex(0, -sinThetaOver2));
                rx.setElement(1, 0, new Complex(0, -sinThetaOver2));
                rx.setElement(1, 1, new Complex(cosThetaOver2));

                return rx;
            }
            LOG.LOG(0, toString() + " not defined for argument");
            return null;
        }

        @Override
        public String toString() { return name; }
    }

    /**
     * Y-rotation gate map: Ry(θ) = [cos(θ/2) -sin(θ/2), sin(θ/2) cos(θ/2)]
     */
    public static class RyMap extends MathMap {
        private final String name = "Ry";

        public RyMap() {}

        @Override
        public MathObject apply(MathObject o) {
            if (o instanceof Complex) {
                double theta = ((Complex) o).re();
                Matrix ry = new Matrix(2, 2);
                float cosThetaOver2 = (float)Math.cos(theta / 2.0);
                float sinThetaOver2 = (float)Math.sin(theta / 2.0);

                ry.setElement(0, 0, new Complex(cosThetaOver2));
                ry.setElement(0, 1, new Complex(-sinThetaOver2));
                ry.setElement(1, 0, new Complex(sinThetaOver2));
                ry.setElement(1, 1, new Complex(cosThetaOver2));

                return ry;
            }
            LOG.LOG(0, toString() + " not defined for argument");
            return null;
        }

        @Override
        public String toString() { return name; }
    }

    /**
     * Z-rotation gate map: Rz(θ) = [exp(-i*θ/2) 0, 0 exp(i*θ/2)]
     */
    public static class RzMap extends MathMap {
        private final String name = "Rz";

        public RzMap() {}

        @Override
        public MathObject apply(MathObject o) {
            if (o instanceof Complex) {
                double theta = ((Complex) o).re();
                Matrix rz = new Matrix(2, 2);
                float halfTheta = (float)(theta / 2.0);

                rz.setElement(0, 0, new Complex((float)Math.cos(halfTheta), -(float)Math.sin(halfTheta)));  // e^(-iθ/2)
                rz.setElement(0, 1, new Complex(0));
                rz.setElement(1, 0, new Complex(0));
                rz.setElement(1, 1, new Complex((float)Math.cos(halfTheta), (float)Math.sin(halfTheta)));   // e^(iθ/2)

                return rz;
            }
            LOG.LOG(0, toString() + " not defined for argument");
            return null;
        }

        @Override
        public String toString() { return name; }
    }

    /**
     * Global phase gate map: Ph(δ) = [exp(i*δ) 0, 0 exp(i*δ)]
     */
    public static class PhMap extends MathMap {
        private final String name = "Ph";

        public PhMap() {}

        @Override
        public MathObject apply(MathObject o) {
            if (o instanceof Complex) {
                double delta = ((Complex) o).re();
                String strPh = "[exp(" + delta + "*i) 0, 0 exp(" + delta + "*i)]";
                Matrix Ph = Matrix.parseMatrix(strPh);
                return Ph;
            }
            LOG.LOG(0, toString() + " not defined for argument");
            return null;
        }

        @Override
        public String toString() { return name; }
    }

    /**
     * Relative phase gate map: RPh(δ) = [1 0, 0 exp(i*δ)]
     */
    public static class RelativePhMap extends MathMap {
        private final String name = "RPh";

        public RelativePhMap() {}

        @Override
        public MathObject apply(MathObject o) {
            if (o instanceof Complex) {
                double delta = ((Complex) o).re();
                String strRPh = "[1 0, 0 exp(" + delta + "*i)]";
                Matrix RPh = Matrix.parseMatrix(strRPh);
                return RPh;
            }
            LOG.LOG(0, toString() + " not defined for argument");
            return null;
        }

        @Override
        public String toString() { return name; }
    }
}
