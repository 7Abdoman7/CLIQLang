package Engine.matrix;

import Engine.*;

/**
 * Core Matrix class containing basic data structure and fundamental operations.
 * This is the refactored core of the original Matrix.java file.
 */
public class MatrixCore extends Argument {
    /**
     * holds the complex components
     */
    protected Complex[][] data;

    /**
     * holds dimension information
     */
    protected int n, m;

    /**
     * holds transpose information
     */
    protected boolean transpose = false;

    /**
     * holds conjugate information
     */
    protected boolean conjugate = false;
    
    /**
     * BLAS optimization data - made accessible to MatrixBLAS
     */
    protected ComplexArray blasData;

    /**
     * constructs a zero (n x m) matrix (n rows, m columns)
     */
    public MatrixCore(int n, int m) {
        this.n = n;
        this.m = m;
        data = new Complex[n][m];
        for (int i = 0; i < n; i++) {
            for (int j = 0; j < m; j++) {
                data[i][j] = new Complex(0);
            }
        }
    }

    /**
     * constructs a zero (n x n) matrix
     */
    public MatrixCore(int n) {
        this(n, n);
        for (int i = 0; i < n; i++) {
            data[i][i] = new Complex(1);
        }
    }

    /**
     * clone constructor
     */
    public MatrixCore(MathObject o) {
        if (o instanceof MatrixCore) {
            MatrixCore m1 = (MatrixCore) o;
            this.n = m1.n();
            this.m = m1.m();
            data = new Complex[n][m];
            for (int i = 0; i < n; i++) {
                for (int j = 0; j < m; j++) {
                    data[i][j] = new Complex(m1.getElement(i, j));
                }
            }
        }
    }

    /**
     * clone method
     */
    public Object clone() {
        return new MatrixCore(this);
    }

    /**
     * transposes the matrix
     */
    public void transpose() {
        transpose = transpose ^ true;
    }

    /**
     * complex conjugates the matrix
     */
    public void conjugate() {
        conjugate = conjugate ^ true;
    }

    /**
     * negates the matrix
     */
    public void negative() {
        for (int i = 0; i < n(); i++) {
            for (int j = 0; j < m(); j++) {
                setElement(i, j, getElement(i, j).negative());
            }
        }
    }

    /**
     * equality predicate
     */
    public boolean equals(MathObject m1) {
        boolean veto = false;
        if (m1 instanceof MatrixCore) {
            MatrixCore m2 = (MatrixCore) m1;
            veto = (m() != m2.m()) || (n() != m2.n());
            veto = veto | (m2.transpose != transpose);

            if (veto)
                return false;

            for (int i = 0; i < n(); i++) {
                for (int j = 0; j < m(); j++) {
                    if (getElement(i, j).equals(m2.getElement(i, j)) == false)
                        return false;
                }
            }
            return true;
        } else
            return false;
    }

    /**
     * returns the element in row n, col m. This method should always be used to
     * access components, since for example the transpose method not really
     * transposes
     * the matrix, but rater sets a flag.
     * 
     * @param n row
     * @param m col
     * @return component
     */
    public Complex getElement(int n, int m) {
        if (conjugate) {
            if (transpose)
                return data[m][n].conjugate();
            else
                return data[n][m].conjugate();
        } else {
            if (transpose)
                return data[m][n];
            else
                return data[n][m];
        }
    }

    /**
     * sets the element in row n, col m to a certain value. This method should
     * always be used to
     * access components, since for example the transpose method not really
     * transposes
     * the matrix, but rater sets a flag.
     * 
     * @param n     row
     * @param m     col
     * @param value new component value
     */
    public void setElement(int n, int m, Complex value) {
        if (conjugate) {
            if (transpose)
                data[m][n].set(value.re(), -value.im());
            else
                data[n][m].set(value.re(), -value.im());
        } else {
            if (transpose)
                data[m][n].set(value.re(), value.im());
            else
                data[n][m].set(value.re(), value.im());
        }
    }

    /**
     * Written By Abdelrahman
     */
    public void setData(Complex[][] data) {
        if (data.length != n || data[0].length != m) {
            throw new IllegalArgumentException("Data dimensions must match matrix dimensions.");
        }
        this.data = data;
    }

    /**
     * returns the number of rows.
     */
    public int n() {
        return (transpose) ? m : n;
    }

    /**
     * returns the number of columns
     */
    public int m() {
        return (transpose) ? n : m;
    }

    /**
     * returns a string representation of the object
     */
    public String toString() {
        String str = new String("\n");

        for (int i = 0; i < n(); i++) {
            for (int j = 0; j < m(); j++) {
                str = str.concat(getElement(i, j).toString() + "\t");
            }
            str = str.concat("\n");
        }
        return str;
    }

    /**
     * returns a parsable string representation of the matrix (complex numbers in
     * machine precision).
     */
    public String toParseableString() {
        String str = new String("[");
        for (int i = 0; i < n(); i++) {
            for (int j = 0; j < m(); j++) {
                str = str.concat(getElement(i, j).toParseableString() + " ");
            }
            if (i < n() - 1)
                str = str.concat(", ");
        }
        str = str.concat("]");
        return str;
    }

    /**
     * Returns true if this matrix is (approximately) diagonal within a tolerance.
     */
    public boolean isDiagonal(float epsilon) {
        if (n() != m()) return false;
        for (int i = 0; i < n(); i++) {
            for (int j = 0; j < m(); j++) {
                if (i == j) continue;
                Complex v = getElement(i, j);
                if (v != null && (Math.abs(v.re()) > epsilon || Math.abs(v.im()) > epsilon)) {
                    return false;
                }
            }
        }
        return true;
    }

    /**
     * Convenience overload using a sensible default epsilon.
     */
    public boolean isDiagonal() {
        return isDiagonal(1e-15f);
    }

    /**
     * Returns the diagonal element at index (i,i).
     */
    public Complex getDiagonalElement(int i) {
        return getElement(i, i);
    }

    /**
     * Sets a single element in the matrix to a numeric value
     * 
     * @param row   row index
     * @param col   column index
     * @param value numeric value to set
     */
    public void set(int row, int col, float value) {
        setElement(row, col, new Complex(value));
    }

    /**
     * Sets a single element in the matrix to a complex value
     * 
     * @param row      row index
     * @param col      column index
     * @param realPart real part of the complex value
     * @param imagPart imaginary part of the complex value
     */
    public void setComplex(int row, int col, float realPart, float imagPart) {
        setElement(row, col, new Complex(realPart, imagPart));
    }

    /**
     * Sets a single element in the matrix to match another complex value
     * 
     * @param row   row index
     * @param col   column index
     * @param value Complex value to set
     */
    public void setComplex(int row, int col, Complex value) {
        setElement(row, col, new Complex(value));
    }

    /**
     * Gets the number of rows in the matrix
     *
     * @return number of rows
     */
    public int getRowDimension() {
        return n();
    }

    /**
     * Gets the number of columns in the matrix
     *
     * @return number of columns
     */
    public int getColumnDimension() {
        return m();
    }

    /**
     * Gets a value from the matrix at the specified position
     *
     * @param row row index
     * @param col column index
     * @return Complex value at the specified position
     */
    public Complex get(int row, int col) {
        return getElement(row, col);
    }

    /**
     * Gets direct access to the underlying data array.
     * WARNING: This breaks encapsulation and should only be used by legacy code.
     * @return the underlying 2D Complex array
     */
    public Complex[][] getData() {
        return data;
    }

    /**
     * Sets the underlying data array directly.
     * WARNING: This breaks encapsulation and should only be used by legacy code.
     * @param data the new 2D Complex array
     */
    public void setDataArray(Complex[][] data) {
        this.data = data;
    }

    /**
     * Interface for expression evaluation
     */
    public interface ExpressionEvaluator {
        /**
         * Evaluates a mathematical expression and returns the result
         *
         * @param expression The expression to evaluate
         * @return The result of the evaluation
         */
        double evaluate(String expression);
    }

    /**
     * Creates a copy of this matrix with all expressions evaluated
     * This can be used with the CustomGateAction class to evaluate expressions
     *
     * @param expressionEvaluator Function to evaluate expressions
     * @return A new matrix with all expressions evaluated
     */
    public MatrixCore evaluateExpressions(ExpressionEvaluator evaluator) {
        MatrixCore result = new MatrixCore(this.n(), this.m());
        for (int i = 0; i < n(); i++) {
            for (int j = 0; j < m(); j++) {
                Complex current = getElement(i, j);
                result.setElement(i, j, current);
            }
        }
        return result;
    }
}