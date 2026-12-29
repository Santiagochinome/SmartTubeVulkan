package com.liskovsoft.smartyoutubetv2.tv.ui.mod.leanback.misc;

import android.content.Context;
import android.graphics.Canvas;
import android.graphics.Color;
import android.graphics.Paint;
import android.os.SystemClock;
import android.view.View;

/** Cargando en píxeles: ocho cuadritos en cuadro que se encienden en orden, diez veces por segundo. */
final class PixelSpinner extends View {
    private static final long STEP_MS = 100;
    // columna y fila de cada cuadrito, en el sentido del reloj
    private static final int[][] RING = {{0, 0}, {1, 0}, {2, 0}, {2, 1}, {2, 2}, {1, 2}, {0, 2}, {0, 1}};
    private static final int[] ALPHA = {255, 200, 150, 105, 70, 45, 45, 45};
    private final Paint mPaint = new Paint();

    PixelSpinner(Context context) {
        super(context);
    }

    @Override
    protected void onDraw(Canvas canvas) {
        int cell = getWidth() / 4;
        int gap = Math.max(1, cell / 4);
        int size = cell * 3 + gap * 2;
        int left = (getWidth() - size) / 2;
        int top = (getHeight() - size) / 2;
        int shadow = Math.max(1, cell / 8);
        int head = (int) (SystemClock.uptimeMillis() / STEP_MS % RING.length);

        for (int i = 0; i < RING.length; i++) {
            int age = (head - i + RING.length) % RING.length;
            int x = left + RING[i][0] * (cell + gap);
            int y = top + RING[i][1] * (cell + gap);
            // sombra para que se vea también sobre un video claro
            mPaint.setColor(Color.argb(ALPHA[age] / 2, 0, 0, 0));
            canvas.drawRect(x + shadow, y + shadow, x + cell + shadow, y + cell + shadow, mPaint);
            mPaint.setColor(Color.argb(ALPHA[age], 58, 190, 245));
            canvas.drawRect(x, y, x + cell, y + cell, mPaint);
        }

        // Android no llama a onDraw mientras está oculto, así que la animación se detiene sola
        postInvalidateDelayed(STEP_MS);
    }
}
