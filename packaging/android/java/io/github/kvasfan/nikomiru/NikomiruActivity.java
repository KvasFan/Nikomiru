// SPDX-License-Identifier: GPL-3.0-only

package io.github.kvasfan.nikomiru;

import android.Manifest;
import android.app.NativeActivity;
import android.content.ClipData;
import android.content.ClipboardManager;
import android.content.Context;
import android.content.Intent;
import android.content.pm.ActivityInfo;
import android.content.pm.PackageManager;
import android.content.res.Configuration;
import android.database.Cursor;
import android.graphics.Insets;
import android.media.AudioFormat;
import android.media.AudioRecord;
import android.media.MediaRecorder;
import android.net.Uri;
import android.os.Build;
import android.os.Bundle;
import android.os.ParcelFileDescriptor;
import android.provider.OpenableColumns;
import android.system.ErrnoException;
import android.system.Os;
import android.view.DisplayCutout;
import android.view.View;
import android.view.ViewGroup;
import android.view.WindowInsets;
import android.view.WindowManager;
import android.view.inputmethod.InputMethodManager;
import java.io.File;
import java.io.FileInputStream;
import java.io.FileOutputStream;
import java.io.IOException;
import java.io.InputStream;
import java.io.OutputStream;
import java.util.Locale;

/**
 * The activity Nikomiru runs in (PORT-006): a NativeActivity, whose window and
 * loop are the native library's, with what only Java can do beside it: the
 * on-screen keyboard's text ({@link KeyboardView}), the clipboard, the files
 * and addresses other apps open with Nikomiru, the full screen and the
 * microphone. The native side calls the methods here from its own thread.
 */
public final class NikomiruActivity extends NativeActivity {
    static {
        // NativeActivity loads the library by itself, but Java finds the
        // native methods below only in a library loaded this way
        System.loadLibrary("nikomiru_android");
    }

    /** The largest file copied in when its provider has no path for it. */
    private static final long MAX_COPY = 8L << 30;
    private static final int RATE = 16_000;
    private static final int ASK_MICROPHONE = 2;

    private KeyboardView keyboard;
    private boolean fullscreen;
    private boolean bright;
    private boolean keyboardShown;

    /** Text typed for good; the characters to take away before and after it. */
    static native void nativeCommit(String text);

    /** Text still being composed: empty when the composition ends. */
    static native void nativeCompose(String text);

    /** Characters deleted around the cursor. */
    static native void nativeDelete(int before, int after);

    /** A key of the keyboard by its Android code, or an edit by its name. */
    static native void nativeEdit(String action);

    /** A file, an address or a text another app gave. */
    static native void nativeOpen(String target);

    /** The system's dark theme, when it changes. */
    static native void nativeDark(boolean dark);

    /** The pixels of each edge under the bars, the cutout and the keyboard. */
    static native void nativeInsets(int left, int top, int right, int bottom);

    /** The screen's dots per inch: the display, its size setting, a fold. */
    static native void nativeDensity(int dpi);

    @Override
    protected void onCreate(Bundle state) {
        super.onCreate(state);
        nativeDensity(getResources().getConfiguration().densityDpi);
        WindowManager.LayoutParams attributes = getWindow().getAttributes();
        attributes.layoutInDisplayCutoutMode =
                WindowManager.LayoutParams.LAYOUT_IN_DISPLAY_CUTOUT_MODE_SHORT_EDGES;
        getWindow().setAttributes(attributes);
        keyboard = new KeyboardView(this);
        addContentView(keyboard, new ViewGroup.LayoutParams(1, 1));
        getWindow().getDecorView().setOnApplyWindowInsetsListener(this::insets);
        if (state == null) {
            open(getIntent());
        }
    }

    @Override
    protected void onNewIntent(Intent intent) {
        super.onNewIntent(intent);
        setIntent(intent);
        open(intent);
    }

    @Override
    public void onConfigurationChanged(Configuration configuration) {
        super.onConfigurationChanged(configuration);
        nativeDensity(configuration.densityDpi);
        nativeDark(isDark());
    }

    @Override
    public void onWindowFocusChanged(boolean focused) {
        super.onWindowFocusChanged(focused);
        // the bars come back with a dialog or another app
        if (focused && fullscreen) {
            applyFullscreen();
        }
    }

    @SuppressWarnings("deprecation") // the one way before Android 11
    private WindowInsets insets(View view, WindowInsets insets) {
        if (Build.VERSION.SDK_INT >= 30) {
            Insets covered = insets.getInsets(WindowInsets.Type.systemBars()
                    | WindowInsets.Type.displayCutout() | WindowInsets.Type.ime());
            boolean shown = insets.isVisible(WindowInsets.Type.ime());
            if (keyboardShown && !shown) {
                nativeEdit("hidden");
            }
            keyboardShown = shown;
            nativeInsets(covered.left, covered.top, covered.right, covered.bottom);
        } else {
            DisplayCutout cutout = insets.getDisplayCutout();
            nativeInsets(
                    Math.max(insets.getSystemWindowInsetLeft(),
                            cutout == null ? 0 : cutout.getSafeInsetLeft()),
                    Math.max(insets.getSystemWindowInsetTop(),
                            cutout == null ? 0 : cutout.getSafeInsetTop()),
                    Math.max(insets.getSystemWindowInsetRight(),
                            cutout == null ? 0 : cutout.getSafeInsetRight()),
                    Math.max(insets.getSystemWindowInsetBottom(),
                            cutout == null ? 0 : cutout.getSafeInsetBottom()));
        }
        return view.onApplyWindowInsets(insets);
    }

    /** Whether the system is dark. */
    public boolean isDark() {
        return (getResources().getConfiguration().uiMode & Configuration.UI_MODE_NIGHT_MASK)
                == Configuration.UI_MODE_NIGHT_YES;
    }

    /** The user's language, as {@code it_IT}. */
    public static String language() {
        Locale locale = Locale.getDefault();
        return locale.getLanguage() + "_" + locale.getCountry();
    }

    // ---- the keyboard

    /** Shows or hides the on-screen keyboard; {@code password}: no learning. */
    public void keyboard(boolean show, boolean password) {
        runOnUiThread(() -> {
            InputMethodManager manager = getSystemService(InputMethodManager.class);
            if (show) {
                keyboard.password = password;
                keyboard.active(true);
                keyboard.requestFocus();
                manager.restartInput(keyboard);
                manager.showSoftInput(keyboard, 0);
            } else {
                manager.hideSoftInputFromWindow(keyboard.getWindowToken(), 0);
                keyboard.active(false);
            }
        });
    }

    // ---- the clipboard

    /** The clipboard's text, or null (Android gives it only to the app in front). */
    public String clipboard() {
        ClipboardManager manager = getSystemService(ClipboardManager.class);
        ClipData clip = manager.getPrimaryClip();
        if (clip == null || clip.getItemCount() == 0) {
            return null;
        }
        CharSequence text = clip.getItemAt(0).coerceToText(this);
        return text == null ? null : text.toString();
    }

    /** Puts a text in the clipboard. */
    public void copy(String text) {
        getSystemService(ClipboardManager.class)
                .setPrimaryClip(ClipData.newPlainText("Nikomiru", text));
    }

    // ---- the full screen

    /**
     * Hides or shows the system bars; {@code wide}: on its side, on a phone
     * (a tablet is wide enough either way).
     */
    public void fullscreen(boolean on, boolean wide) {
        runOnUiThread(() -> {
            fullscreen = on;
            boolean phone = getResources().getConfiguration().smallestScreenWidthDp < 600;
            setRequestedOrientation(on && wide && phone
                    ? ActivityInfo.SCREEN_ORIENTATION_SENSOR_LANDSCAPE
                    : ActivityInfo.SCREEN_ORIENTATION_UNSPECIFIED);
            applyFullscreen();
        });
    }

    @SuppressWarnings("deprecation") // the one way before Android 11
    private void applyFullscreen() {
        View decor = getWindow().getDecorView();
        decor.setSystemUiVisibility(fullscreen
                ? View.SYSTEM_UI_FLAG_IMMERSIVE_STICKY
                        | View.SYSTEM_UI_FLAG_FULLSCREEN
                        | View.SYSTEM_UI_FLAG_HIDE_NAVIGATION
                        | View.SYSTEM_UI_FLAG_LAYOUT_STABLE
                        | View.SYSTEM_UI_FLAG_LAYOUT_FULLSCREEN
                        | View.SYSTEM_UI_FLAG_LAYOUT_HIDE_NAVIGATION
                : bright
                ? View.SYSTEM_UI_FLAG_LIGHT_STATUS_BAR
                        | View.SYSTEM_UI_FLAG_LIGHT_NAVIGATION_BAR
                : View.SYSTEM_UI_FLAG_VISIBLE);
    }

    /** Dark icons in the system's bars, over a bright page. */
    public void bright(boolean on) {
        runOnUiThread(() -> {
            bright = on;
            applyFullscreen();
        });
    }

    // ---- what other apps open

    private void open(Intent intent) {
        if (intent == null || intent.getAction() == null) {
            return;
        }
        // reopened from the recent apps: the old file is not asked for again
        if ((intent.getFlags() & Intent.FLAG_ACTIVITY_LAUNCHED_FROM_HISTORY) != 0) {
            return;
        }
        if (Intent.ACTION_VIEW.equals(intent.getAction())) {
            Uri uri = intent.getData();
            if (uri != null) {
                open(uri);
            }
        } else if (Intent.ACTION_SEND.equals(intent.getAction())) {
            Uri uri = stream(intent);
            String text = intent.getStringExtra(Intent.EXTRA_TEXT);
            if (uri != null) {
                open(uri);
            } else if (text != null) {
                // a shared page: its address, often after its title
                for (String word : text.trim().split("\\s+")) {
                    if (word.startsWith("https://") || word.startsWith("http://")) {
                        nativeOpen(word);
                        break;
                    }
                }
            }
        }
    }

    @SuppressWarnings("deprecation") // the typed getter is Android 13's
    private static Uri stream(Intent intent) {
        return intent.getParcelableExtra(Intent.EXTRA_STREAM);
    }

    private void open(Uri uri) {
        String scheme = uri.getScheme();
        if ("content".equals(scheme)) {
            // a provider may be slow: not on the interface's thread
            new Thread(() -> {
                String path = path(uri);
                if (path != null) {
                    nativeOpen(path);
                }
            }, "open").start();
        } else if ("file".equals(scheme)) {
            String path = uri.getPath();
            // never the app's own files, which another app could name
            if (path != null && !path.contains("/../")
                    && (path.startsWith("/storage/") || path.startsWith("/sdcard/"))) {
                nativeOpen(path);
            }
        } else if ("http".equals(scheme) || "https".equals(scheme)
                || "nikomiru".equals(scheme)) {
            nativeOpen(uri.toString());
        }
    }

    /**
     * The file behind a {@code content://} address: its own path when it is on
     * the shared storage and may be read there (subtitles and the next episode
     * are looked for beside it), or else a copy in the app's cache.
     */
    private String path(Uri uri) {
        try (ParcelFileDescriptor file = getContentResolver().openFileDescriptor(uri, "r")) {
            if (file != null) {
                String path = Os.readlink("/proc/self/fd/" + file.getFd());
                if (path.startsWith("/storage/") && new File(path).canRead()) {
                    return path;
                }
            }
        } catch (IOException | ErrnoException | SecurityException e) {
            // read as a stream below
        }
        String name = name(uri);
        File folder = new File(getCacheDir(), "opened");
        File out = new File(folder, name);
        folder.mkdirs();
        // only the last file opened this way is kept
        File[] old = folder.listFiles();
        if (old != null) {
            for (File file : old) {
                file.delete();
            }
        }
        try (InputStream in = getContentResolver().openInputStream(uri);
                OutputStream to = new FileOutputStream(out)) {
            if (in == null) {
                return null;
            }
            byte[] buffer = new byte[1 << 16];
            long total = 0;
            for (int n = in.read(buffer); n > 0; n = in.read(buffer)) {
                total += n;
                if (total > MAX_COPY) {
                    throw new IOException("too large");
                }
                to.write(buffer, 0, n);
            }
            return out.getPath();
        } catch (IOException | SecurityException e) {
            out.delete();
            return null;
        }
    }

    /** The file's name as its provider says, never a path. */
    private String name(Uri uri) {
        String name = null;
        try (Cursor cursor = getContentResolver().query(
                uri, new String[] {OpenableColumns.DISPLAY_NAME}, null, null, null)) {
            if (cursor != null && cursor.moveToFirst()) {
                name = cursor.getString(0);
            }
        } catch (RuntimeException e) {
            // a provider that does not answer: the address's own name
        }
        if (name == null) {
            name = uri.getLastPathSegment();
        }
        name = name == null ? "" : name.replaceAll("[/\\\\\\x00-\\x1f]", "_");
        return name.isEmpty() || name.startsWith(".") ? "file" + name : name;
    }

    // ---- the microphone (SHD-001)

    /** Whether the microphone may be used; if not, Android asks the user. */
    public boolean microphone() {
        if (checkSelfPermission(Manifest.permission.RECORD_AUDIO)
                == PackageManager.PERMISSION_GRANTED) {
            return true;
        }
        runOnUiThread(() -> requestPermissions(
                new String[] {Manifest.permission.RECORD_AUDIO}, ASK_MICROPHONE));
        return false;
    }

    /**
     * Records {@code ms} milliseconds as raw 16 kHz mono samples of 16 bits
     * into {@code path}, until the file {@code stop} exists. Returns why it
     * failed, or null.
     */
    public String record(String path, int ms, String stop) {
        if (checkSelfPermission(Manifest.permission.RECORD_AUDIO)
                != PackageManager.PERMISSION_GRANTED) {
            return "not allowed";
        }
        int least = AudioRecord.getMinBufferSize(
                RATE, AudioFormat.CHANNEL_IN_MONO, AudioFormat.ENCODING_PCM_16BIT);
        if (least <= 0) {
            return "no microphone";
        }
        AudioRecord recorder = new AudioRecord(MediaRecorder.AudioSource.VOICE_RECOGNITION, RATE,
                AudioFormat.CHANNEL_IN_MONO, AudioFormat.ENCODING_PCM_16BIT,
                Math.max(least, RATE));
        if (recorder.getState() != AudioRecord.STATE_INITIALIZED) {
            recorder.release();
            return "no microphone";
        }
        File end = new File(stop);
        byte[] buffer = new byte[RATE / 5];
        long left = (long) ms * RATE / 1000 * 2;
        try (OutputStream out = new FileOutputStream(path)) {
            recorder.startRecording();
            while (left > 0 && !end.exists()) {
                int n = recorder.read(buffer, 0, (int) Math.min(buffer.length, left));
                if (n <= 0) {
                    return "the microphone stopped (" + n + ")";
                }
                out.write(buffer, 0, n);
                left -= n;
            }
            return null;
        } catch (IOException | IllegalStateException e) {
            return e.toString();
        } finally {
            recorder.release();
        }
    }
}
