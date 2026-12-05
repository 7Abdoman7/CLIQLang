package CLIQ.web;

import org.junit.jupiter.api.Test;
import org.springframework.http.HttpStatus;
import org.springframework.http.ResponseEntity;

import java.util.Map;

import static org.junit.jupiter.api.Assertions.*;

class CliqControllerTest {

    private final CliqController controller = new CliqController();

    @Test
    void healthEndpointReturnsOk() {
        ResponseEntity<Map<String, String>> response = controller.health();

        assertEquals(HttpStatus.OK, response.getStatusCode());
        assertNotNull(response.getBody());
        assertEquals("OK", response.getBody().get("status"));
    }

    @Test
    void executeRejectsEmptyCode() {
        ResponseEntity<Map<String, Object>> response = controller.executeCliqCode(Map.of("code", "   "));

        assertEquals(HttpStatus.BAD_REQUEST, response.getStatusCode());
        assertNotNull(response.getBody());
        assertEquals(Boolean.FALSE, response.getBody().get("success"));
        assertEquals("No code provided", response.getBody().get("error"));
    }

    @Test
    void executeReturnsCapturedOutputForValidProgram() {
        ResponseEntity<Map<String, Object>> response = controller.executeCliqCode(Map.of(
                "code",
                "H[0]\n"
        ));

        assertEquals(HttpStatus.OK, response.getStatusCode());
        assertNotNull(response.getBody());
        assertEquals(Boolean.TRUE, response.getBody().get("success"));
        String output = (String) response.getBody().get("output");
        assertNotNull(output);
        assertTrue(output.contains("Final State Vector"));
        assertTrue(output.contains("P = 0.500000"));
    }

    @Test
    void executeReturnsServerErrorForInvalidProgram() {
        ResponseEntity<Map<String, Object>> response = controller.executeCliqCode(Map.of(
                "code",
                "if 1:\nH[0]\n"
        ));

        assertEquals(HttpStatus.INTERNAL_SERVER_ERROR, response.getStatusCode());
        assertNotNull(response.getBody());
        assertEquals(Boolean.FALSE, response.getBody().get("success"));
        String error = (String) response.getBody().get("error");
        assertNotNull(error);
        assertFalse(error.isBlank());
    }
}
