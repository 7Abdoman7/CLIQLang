package CLIQ.CLI;

public class InfoOperation extends GateOperation {
    private final String message;

    public InfoOperation(String message, int lineNumber) {
        super("INFO", "[]", "[]", lineNumber);
        this.message = message;
    }

    public String getMessage() {
        return message;
    }

    public boolean isInfo() {
        return true;
    }

    @Override
    public String toString() {
        return String.format("L%d: %s", getLineNumber(), message);
    }
} 