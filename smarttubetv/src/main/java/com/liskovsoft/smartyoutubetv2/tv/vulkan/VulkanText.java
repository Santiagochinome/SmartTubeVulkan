package com.liskovsoft.smartyoutubetv2.tv.vulkan;

import java.text.Normalizer;

/**
 * La letra de la pantalla solo tiene Latin-1. Lo demas se cambia por su equivalente (comillas, rayas, letras
 * "de adorno") y lo que no tiene ninguno, como los emojis, se quita sin dejar huecos.
 */
final class VulkanText {
    private VulkanText() {
    }

    /** Una linea lista para el formato de texto que lee Rust (sin tabuladores ni saltos). */
    static String clean(CharSequence text) {
        if (text == null) {
            return "";
        }
        // NFC junta las letras que vienen separadas de su tilde
        String source = Normalizer.normalize(text, Normalizer.Form.NFC);
        StringBuilder result = new StringBuilder(source.length());
        for (int i = 0; i < source.length(); ) {
            int code = source.codePointAt(i);
            i += Character.charCount(code);
            if (code == '\t' || code == '\n') {
                append(result, " ");
            } else if (code < 256) {
                append(result, String.valueOf((char) code));
            } else {
                append(result, replacement(code));
            }
        }
        return result.toString().trim();
    }

    private static void append(StringBuilder result, String piece) {
        for (int i = 0; i < piece.length(); i++) {
            char c = piece.charAt(i);
            // al quitar un emoji quedaban dos espacios seguidos
            if (c != ' ' || result.length() == 0 || result.charAt(result.length() - 1) != ' ') {
                result.append(c);
            }
        }
    }

    private static String replacement(int code) {
        switch (code) {
            case '‘': case '’': case '‚': case '′':
                return "'";
            case '“': case '”': case '„': case '″':
                return "\"";
            case '‐': case '‑': case '‒': case '–': case '—': case '―': case '−':
                return "-";
            case '…':
                return "...";
            case '•': case '‧': case '∙':
                return "·";
            case '⁄':
                return "/";
            case '｜': case '┃': case '│':
                return "|";
            case '€':
                return "EUR";
            case 'œ':
                return "oe";
            case 'Œ':
                return "OE";
            default:
                break;
        }
        // letras "de adorno" (negritas, anchas, en circulo) y letras con signos que Latin-1 no tiene
        String plain = Normalizer.normalize(new String(Character.toChars(code)), Normalizer.Form.NFKD);
        StringBuilder kept = new StringBuilder();
        for (int i = 0; i < plain.length(); i++) {
            char c = plain.charAt(i);
            if (c < 256) {
                kept.append(c);
            }
        }
        return kept.toString();
    }
}
