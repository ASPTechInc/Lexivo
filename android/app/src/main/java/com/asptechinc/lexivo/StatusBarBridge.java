package com.asptechinc.lexivo;

import android.app.Activity;
import android.os.Build;
import android.view.Window;

import androidx.core.view.WindowCompat;

/**
 * Lets the Rust game engine match the icons of the status bar to the theme chosen in Lexivo.
 * The methods are only called from Rust, so the unused warning is suppressed.
 */
@SuppressWarnings("unused")
public final class StatusBarBridge {
    private StatusBarBridge() {
    }

    /**
     * Uses dark icons on the light theme and light icons on the dark theme.
     */
    public static void setLightTheme(Activity activity, boolean isLight) {
        // Before Android 15 the status bar has a dark background, which needs light icons
        if (Build.VERSION.SDK_INT < Build.VERSION_CODES.VANILLA_ICE_CREAM) {
            return;
        }
        activity.runOnUiThread(() -> {
            Window window = activity.getWindow();
            WindowCompat.getInsetsController(window, window.getDecorView())
                    .setAppearanceLightStatusBars(isLight);
        });
    }
}
