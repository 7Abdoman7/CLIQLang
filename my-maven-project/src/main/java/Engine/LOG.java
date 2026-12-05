

package Engine;

import java.io.*;
import javax.swing.*;

public class LOG {
	public static boolean errorFlag = false;
	private static int debuglevel = 0;
	protected static JTextArea output;

	public static void LOG(int level, String str) {
	if (output == null) {
	}
	else {
	    if (level <= debuglevel) output.append(str+"\n");
	}
    }

	public static void ERROR(String expression, String msg, int pos) {
		if ((!errorFlag) || (debuglevel > 0)) {
			errorFlag = true;
			String str = "";
			str = str.concat(msg + "\n");
			str = str.concat(expression + "\n");
			for (int i = 1; i < pos; i++) {
				str = str.concat(" ");
			}
			if (pos != 0)
				str = str.concat("^\n");

			if (output != null)
				output.append(str);
		}
	}

	public static void reset() {
		errorFlag = false;
	}

	public static void setDebuglevel(int newDebuglevel) {
		debuglevel = newDebuglevel;
	}

	public static int getDebuglevel() {
		return debuglevel;
	}

	public static void setOutputArea(JTextArea newOutput) {
		output = newOutput;
	}

}
